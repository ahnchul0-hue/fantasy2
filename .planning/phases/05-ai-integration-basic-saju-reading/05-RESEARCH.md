# Phase 5: AI Integration & Basic Saju Reading - Research

**Researched:** 2026-03-27
**Confidence:** HIGH
**Scope:** SAJU-01, SAJU-05, SAJU-06, SAJU-07

---

## 1. Claude Messages API -- Streaming SSE via Rust reqwest

### API 구조

Claude Messages API는 `POST https://api.anthropic.com/v1/messages`로 호출한다. 스트리밍 모드는 `"stream": true`를 body에 포함하면 SSE(Server-Sent Events) 형식으로 응답한다.

**필수 헤더:**
```
x-api-key: {API_KEY}
anthropic-version: 2023-06-01
content-type: application/json
```

**요청 body 구조:**
```json
{
  "model": "claude-sonnet-4-20250514",
  "max_tokens": 4096,
  "system": "시스템 프롬프트 (사주 해석 전문가 역할 설정)",
  "messages": [
    {"role": "user", "content": "사주 데이터 + 해석 요청"}
  ],
  "stream": true
}
```

### Rust reqwest 스트리밍 구현

`reqwest` 0.12.x의 `stream` feature를 사용하여 SSE 이벤트를 파싱한다. 현재 workspace Cargo.toml에 reqwest가 없으므로 추가 필요하다.

**핵심 패턴:**
```rust
// reqwest로 SSE 스트림 소비
let response = client
    .post("https://api.anthropic.com/v1/messages")
    .header("x-api-key", &api_key)
    .header("anthropic-version", "2023-06-01")
    .json(&request_body)
    .send()
    .await?;

let mut stream = response.bytes_stream();
while let Some(chunk) = stream.next().await {
    // SSE 이벤트 파싱: "event: content_block_delta\ndata: {...}\n\n"
    // delta.text 추출 후 클라이언트에 전달
}
```

**SSE 이벤트 타입 (Claude API):**
- `message_start` -- 메시지 메타데이터 (model, usage)
- `content_block_start` -- 콘텐츠 블록 시작
- `content_block_delta` -- 텍스트 청크 (`delta.text` 필드)
- `content_block_stop` -- 블록 완료
- `message_delta` -- 최종 usage (stop_reason, output_tokens)
- `message_stop` -- 스트림 종료

**의존성 추가 (workspace Cargo.toml):**
```toml
reqwest = { version = "0.12", features = ["json", "stream", "rustls-tls"] }
futures-util = "0.3"  # for StreamExt
```

**saju-engine Cargo.toml에 추가:**
```toml
reqwest = { workspace = true }
futures-util = "0.3"
tokio = { workspace = true }
```

### Retry & Timeout 전략

- **Timeout:** 30초 (Claude 응답은 보통 2-5초, 복잡한 해석은 최대 15초)
- **Retry:** 429 (rate limit)는 `Retry-After` 헤더 기반 대기, 500/502/503은 exponential backoff (1s, 2s, 4s), 최대 3회
- **Circuit Breaker:** 연속 5회 실패 시 30초간 요청 차단, 캐시된 해석 반환 + 면책 문구 표시

### 비용 추정

- Claude Sonnet: 입력 $3/MTok, 출력 $15/MTok
- 사주 기본 분석 1건 예상: 입력 ~2,000 토큰 (시스템 프롬프트 + 사주 데이터), 출력 ~2,000 토큰 (7-10 단락)
- 건당 비용: ~$0.006 + ~$0.030 = ~$0.036 (약 50원)
- 캐싱으로 동일 사주 반복 요청 비용 제거

---

## 2. 십신 (Ten Gods) 분석 알고리즘

### 십신이란

십신은 일간(日干, 일주의 천간)을 기준으로 다른 7개 천간(년간, 월간, 시간 + 각 지지의 지장간)과의 관계를 정의하는 시스템이다. 사주 해석의 핵심 분석 도구이다.

### 십신 결정 로직

일간(me)과 대상 천간(target)의 관계는 두 가지 축으로 결정된다:

1. **오행 관계** (일간 오행 vs 대상 오행):
   - 같은 오행 = 비견/겁재 (比肩/劫財)
   - 내가 생하는 오행 = 식신/상관 (食神/傷官)
   - 나를 생하는 오행 = 편인/정인 (偏印/正印)
   - 내가 극하는 오행 = 편재/정재 (偏財/正財)
   - 나를 극하는 오행 = 편관/정관 (偏官/正官)

2. **음양 관계** (같은 음양 vs 다른 음양):
   - 같은 음양 = 편(偏) 계열
   - 다른 음양 = 정(正) 계열

**십신 매핑 테이블:**

| 오행 관계 | 같은 음양 (편) | 다른 음양 (정) |
|-----------|---------------|---------------|
| 같은 오행 | 비견 (比肩) | 겁재 (劫財) |
| 내가 생 | 식신 (食神) | 상관 (傷官) |
| 나를 생 | 편인 (偏印) | 정인 (正印) |
| 내가 극 | 편재 (偏財) | 정재 (正財) |
| 나를 극 | 편관 (偏官) | 정관 (正官) |

### Rust 구현 설계

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TenGod {
    BiGyeon,    // 비견 (比肩) - Companion
    GeobJae,    // 겁재 (劫財) - Rob Wealth
    SikSin,     // 식신 (食神) - Eating God
    SangGwan,   // 상관 (傷官) - Hurting Officer
    PyeonIn,    // 편인 (偏印) - Indirect Seal
    JeongIn,    // 정인 (正印) - Direct Seal
    PyeonJae,   // 편재 (偏財) - Indirect Wealth
    JeongJae,   // 정재 (正財) - Direct Wealth
    PyeonGwan,  // 편관 (偏官) - Indirect Officer (Seven Killings)
    JeongGwan,  // 정관 (正官) - Direct Officer
}

/// 오행 상생상극 관계
fn element_relation(me: FiveElement, target: FiveElement) -> ElementRelation {
    // 상생 순서: 木→火→土→金→水→木
    // 상극 순서: 木→土→水→火→金→木
    match (me, target) {
        _ if me == target => ElementRelation::Same,
        _ if generates(me) == target => ElementRelation::IGenerate,
        _ if generates(target) == me => ElementRelation::GeneratesMe,
        _ if controls(me) == target => ElementRelation::IControl,
        _ if controls(target) == me => ElementRelation::ControlsMe,
        _ => unreachable!()
    }
}

/// 십신 결정
pub fn determine_ten_god(day_stem: HeavenlyStem, target_stem: HeavenlyStem) -> TenGod {
    let relation = element_relation(day_stem.element(), target_stem.element());
    let same_yinyang = day_stem.yinyang() == target_stem.yinyang();

    match (relation, same_yinyang) {
        (Same, true) => TenGod::BiGyeon,
        (Same, false) => TenGod::GeobJae,
        (IGenerate, true) => TenGod::SikSin,
        (IGenerate, false) => TenGod::SangGwan,
        (GeneratesMe, true) => TenGod::PyeonIn,
        (GeneratesMe, false) => TenGod::JeongIn,
        (IControl, true) => TenGod::PyeonJae,
        (IControl, false) => TenGod::JeongJae,
        (ControlsMe, true) => TenGod::PyeonGwan,
        (ControlsMe, false) => TenGod::JeongGwan,
    }
}
```

### 사주팔자의 십신 분석 출력

FourPillars에 대해 일간 기준으로 7개 십신 계산:
- 년간(年干)의 십신
- 월간(月干)의 십신
- 일간은 자기 자신 (비견)
- 시간(時干)의 십신 (시주가 있는 경우)

이것을 구조체로 출력:
```rust
pub struct TenGodAnalysis {
    pub year_stem: TenGod,    // 년간 십신
    pub month_stem: TenGod,   // 월간 십신
    pub day_stem: TenGod,     // 항상 비견 (자기 자신)
    pub hour_stem: Option<TenGod>, // 시간 십신
}
```

---

## 3. 오행 균형 분석 (Five Element Balance)

### 분석 목적

사주팔자의 8글자(4천간 + 4지지)가 포함하는 오행의 분포를 분석한다. 오행이 균등하면 좋고, 특정 오행이 과다하거나 부족하면 그에 따른 성격적 특성과 조언이 달라진다.

### 오행 카운팅 대상

**기본 카운팅 (천간 + 지지 본기):**
- 4개 천간(년/월/일/시)의 오행
- 4개 지지(년/월/일/시)의 오행
- 총 8개 요소의 오행 분포

**심화 카운팅 (지장간 포함):**
지장간(地藏干)은 각 지지 속에 숨어있는 천간(1~3개)이다. 더 정밀한 분석을 위해 지장간의 오행도 카운팅한다.

### 지장간 (Hidden Stems) 데이터 테이블

현재 codebase에 지장간 데이터가 없다. 구현 필요.

| 지지 | 본기 (主氣) | 중기 (中氣) | 여기 (餘氣) |
|------|------------|------------|------------|
| 子 (자) | 癸 (계/수) | | |
| 丑 (축) | 己 (기/토) | 癸 (계/수) | 辛 (신/금) |
| 寅 (인) | 甲 (갑/목) | 丙 (병/화) | 戊 (무/토) |
| 卯 (묘) | 乙 (을/목) | | |
| 辰 (진) | 戊 (무/토) | 乙 (을/목) | 癸 (계/수) |
| 巳 (사) | 丙 (병/화) | 庚 (경/금) | 戊 (무/토) |
| 午 (오) | 丁 (정/화) | 己 (기/토) | |
| 未 (미) | 己 (기/토) | 丁 (정/화) | 乙 (을/목) |
| 申 (신) | 庚 (경/금) | 壬 (임/수) | 戊 (무/토) |
| 酉 (유) | 辛 (신/금) | | |
| 戌 (술) | 戊 (무/토) | 辛 (신/금) | 丁 (정/화) |
| 亥 (해) | 壬 (임/수) | 甲 (갑/목) | |

### Rust 구현 설계

```rust
pub struct FiveElementBalance {
    pub wood: u8,   // 목 개수
    pub fire: u8,   // 화 개수
    pub earth: u8,  // 토 개수
    pub metal: u8,  // 금 개수
    pub water: u8,  // 수 개수
    pub dominant: FiveElement,   // 가장 많은 오행
    pub deficient: FiveElement,  // 가장 적은 오행
}

/// 지장간 반환 (본기, 중기, 여기)
pub fn hidden_stems(branch: EarthlyBranch) -> Vec<HeavenlyStem> {
    match branch {
        Ja => vec![Gye],
        Chuk => vec![Gi, Gye, Sin],
        In => vec![Gap, Byeong, Mu],
        // ... 모든 12지지
    }
}
```

---

## 4. 용신 (Favorable Element) 식별

### 용신이란

용신(用神)은 사주의 오행 균형을 맞추기 위해 필요한 핵심 오행이다. 사주 해석에서 가장 중요한 개념 중 하나로, "어떤 오행이 이 사주에 가장 도움이 되는가"를 결정한다.

### 용신 결정 방법

용신 결정은 사주학에서 가장 논쟁이 많은 영역이다. 여러 학파가 존재하며, 이 프로젝트에서는 **억부법(抑扶法)** 기반의 기본 로직을 사용하되, 세밀한 판단은 AI에게 위임한다.

**억부법 기본 원리:**

1. **일간의 강약 판단:**
   - 일간을 돕는 오행(비겁, 인성)의 힘이 강하면 = 신강(身强)
   - 일간을 약화하는 오행(식상, 재성, 관성)의 힘이 강하면 = 신약(身弱)

2. **용신 결정:**
   - 신강(身强)이면: 일간의 힘을 빼는 오행이 용신 (식상, 재성, 관성)
   - 신약(身弱)이면: 일간의 힘을 보태는 오행이 용신 (비겁, 인성)

### 구현 전략

용신 결정은 매우 복잡하고 학파별 차이가 크다. **Phase 5에서는 알고리즘적 용신 계산을 완벽히 구현하지 않는다.** 대신:

1. **오행 균형 데이터를 AI 프롬프트에 포함** -- Claude가 사주 전문가로서 판단
2. **간단한 신강/신약 판단 로직만 구현** -- 월지(월주 지지)가 일간을 생하는지 여부 중심
3. **AI가 제안한 용신을 응답에 포함** -- 사용자에게는 AI 해석으로 전달

**이유:** 용신 결정의 정확도가 전체 해석의 정확도를 좌우한다. 알고리즘으로 잘못된 용신을 AI에게 주면 전체 해석이 틀어진다. 차라리 오행 분포 데이터를 AI에게 주고 AI가 판단하게 하는 것이 더 안전하다. Phase 10 A/B 테스트에서 검증 후 점진적으로 알고리즘화한다.

```rust
pub struct DayMasterStrength {
    pub is_strong: bool,         // 신강 여부 (간략 판단)
    pub supporting_count: u8,    // 일간을 돕는 요소 수
    pub weakening_count: u8,     // 일간을 약화하는 요소 수
    pub month_support: bool,     // 월지가 일간을 생하는지
}
```

---

## 5. 프롬프트 엔지니어링 -- Anti-Hallucination 전략

### 핵심 원칙: AI는 해석만, 계산은 절대 하지 않음 (SAJU-07)

이것이 전체 아키텍처의 가장 중요한 원칙이다. AI에게는 사전 계산된 데이터만 제공하고, AI는 그 데이터를 자연어로 해석한다.

### 프롬프트 모듈 구조

CONTEXT.md D-10 결정에 따라 모듈식 프롬프트를 사용한다:

```
┌────────────────────────────────────────────┐
│            System Prompt (시스템)            │
│  - 역할 설정: 사주 해석 전문가               │
│  - 톤 설정: 친근한 존댓말 (D-01)            │
│  - 금지 사항: 사주 계산 금지, 직접 부정 금지   │
│  - 출력 형식: 카테고리별 구조 (D-03)         │
│  - 용어 스타일: 전문용어 + 괄호 설명 (D-05)  │
└────────────────────────────────────────────┘
          +
┌────────────────────────────────────────────┐
│         Saju Data Module (사주 데이터)       │
│  - 사주팔자 (4주 천간/지지)                  │
│  - 십신 분석 결과                           │
│  - 오행 분포                               │
│  - 음력/양력 날짜                           │
│  - 대운/세운 현재 주기                       │
└────────────────────────────────────────────┘
          +
┌────────────────────────────────────────────┐
│       Instruction Module (해석 지침)         │
│  - 기본 분석: 성격 → 적성 → 인생흐름 → 조언  │
│  - 분량: 7-10 단락 (D-02)                   │
│  - 부정 표현: 완곡 표현 사용 (D-04)          │
└────────────────────────────────────────────┘
```

### Anti-Hallucination 전략

1. **Structured Fact Injection:**
   프롬프트에 사주 데이터를 정형화된 표 형식으로 주입한다. AI가 참조할 수 있는 명확한 "ground truth"를 제공한다.

   ```
   ## 사주팔자 분석 데이터 (계산 완료 - 아래 데이터만 기반으로 해석하세요)

   | 구분 | 천간 | 지지 | 오행 | 십신 |
   |------|------|------|------|------|
   | 년주 | 甲(갑) | 子(자) | 木/水 | 편인 |
   | 월주 | 丙(병) | 寅(인) | 火/木 | 식신 |
   | 일주 | 壬(임) | 午(오) | 水/火 | (본인) |
   | 시주 | 庚(경) | 戌(술) | 金/土 | 편인 |
   ```

2. **Explicit Prohibition:**
   ```
   [중요] 사주 계산을 직접 수행하지 마세요. 위 데이터는 만세력 엔진이 계산한
   정확한 결과입니다. 천간, 지지, 오행, 십신을 변경하거나 재계산하지 마세요.
   ```

3. **Output Anchoring:**
   응답에서 사주 데이터를 인용하도록 요구하여, AI가 자체 계산을 하지 않고 주어진 데이터를 참조하는지 검증 가능하게 한다.
   ```
   해석 시 반드시 위 표의 천간/지지/십신을 직접 인용하여 설명하세요.
   예: "일주가 壬午(임오)이시니, 물(水)의 기운을 타고나셨습니다..."
   ```

4. **Response Validation (Rust 측):**
   AI 응답을 파싱하여, 원본 사주 데이터와 모순되는 내용이 없는지 기본 검증한다.
   - 천간/지지 이름이 AI 응답에서 원본과 일치하는지 확인
   - 오행 이름이 원본과 일치하는지 확인
   - 모순 발견 시 재요청 또는 캐시된 해석 사용

### 프롬프트 DB 저장 및 버전 관리 (D-11)

```sql
-- 새 migration 필요
CREATE TABLE prompt_templates (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    reading_type VARCHAR(30) NOT NULL,     -- 'basic', 'compatibility', 'daily', etc.
    module_type VARCHAR(30) NOT NULL,      -- 'system', 'data', 'instruction'
    version VARCHAR(20) NOT NULL,          -- 'v1.0', 'v1.1', etc.
    content TEXT NOT NULL,
    is_active BOOLEAN NOT NULL DEFAULT false,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT uq_prompt_version UNIQUE (reading_type, module_type, version)
);

CREATE INDEX idx_prompt_templates_active ON prompt_templates (reading_type, module_type)
    WHERE is_active = true;
```

---

## 6. SSE 스트리밍 파이프라인: Rust -> TS Gateway -> Flutter

### End-to-End 스트리밍 아키텍처

```
Flutter App                  TS Gateway                 Rust Backend              Claude API
    │                            │                           │                        │
    │  GET /api/saju/reading     │                           │                        │
    │  Accept: text/event-stream │                           │                        │
    │ ─────────────────────────> │                           │                        │
    │                            │  POST /internal/saju/     │                        │
    │                            │  reading/stream            │                        │
    │                            │ ────────────────────────> │                        │
    │                            │                           │  POST /v1/messages      │
    │                            │                           │  stream: true           │
    │                            │                           │ ──────────────────────> │
    │                            │                           │                        │
    │                            │                           │  <── SSE: content_block │
    │                            │   <── SSE chunk           │      _delta             │
    │  <── SSE chunk             │                           │                        │
    │                            │                           │  <── SSE: message_stop  │
    │                            │   <── SSE: done           │                        │
    │  <── SSE: done             │                           │                        │
```

### Layer 1: Rust Backend (SSE Producer)

axum의 `Sse` + `Event` 타입을 사용하여 스트림을 생성한다.

```rust
use axum::response::sse::{Event, Sse};
use futures_util::stream::Stream;

async fn stream_saju_reading(
    // ...
) -> Sse<impl Stream<Item = Result<Event, anyhow::Error>>> {
    let stream = async_stream::stream! {
        // 1. 사주 계산 (즉시)
        let saju_result = calculate_four_pillars(&birth)?;
        let analysis = analyze_saju(&saju_result);

        // 2. 계산 결과를 먼저 전송
        yield Ok(Event::default()
            .event("saju_data")
            .json_data(&saju_result)?);

        // 3. Claude API 스트리밍 호출
        let prompt = build_prompt(&saju_result, &analysis);
        let mut claude_stream = claude_client.stream_message(prompt).await?;

        while let Some(chunk) = claude_stream.next().await {
            yield Ok(Event::default()
                .event("interpretation")
                .data(chunk.text));
        }

        // 4. 스트림 종료
        yield Ok(Event::default().event("done").data(""));
    };

    Sse::new(stream)
}
```

### Layer 2: TS Gateway (SSE Proxy)

Hono에서 Rust 백엔드의 SSE를 받아 Flutter에 전달한다. Gateway는 인증/rate limit 확인 후 투명하게 프록시한다.

```typescript
// Hono SSE streaming proxy
app.get('/api/saju/reading/stream', authMiddleware, async (c) => {
  const backendUrl = `${BACKEND_URL}/internal/saju/reading/stream`;

  const response = await fetch(backendUrl, {
    headers: {
      'X-User-Id': c.get('userId'),
      'X-Internal-Key': INTERNAL_KEY,
      'Accept': 'text/event-stream',
    },
  });

  // 투명 프록시: 백엔드 SSE를 그대로 클라이언트에 전달
  return new Response(response.body, {
    headers: {
      'Content-Type': 'text/event-stream',
      'Cache-Control': 'no-cache',
      'Connection': 'keep-alive',
    },
  });
});
```

### Layer 3: Flutter (SSE Consumer)

Dio는 기본적으로 SSE를 직접 지원하지 않는다. 두 가지 선택지:

**옵션 A: Dio responseType: ResponseType.stream 사용**
```dart
final response = await dio.get(
  '/api/saju/reading/stream',
  options: Options(responseType: ResponseType.stream),
);
final stream = response.data.stream as Stream<List<int>>;
// UTF-8 디코딩 후 SSE 이벤트 수동 파싱
```

**옵션 B: 전용 SSE 패키지 사용 (flutter_client_sse 등)**
- 별도 패키지 의존성 추가 필요
- SSE 파싱이 깔끔하지만, Dio 인터셉터(인증 토큰 자동 주입)를 활용할 수 없음

**권장: 옵션 A** -- Dio의 기존 인터셉터(인증 토큰 자동 주입, 401 리프레시)를 활용하고, SSE 파싱 유틸리티만 직접 구현한다. SSE 프로토콜이 단순하여(줄 단위 파싱) 별도 패키지 없이 충분하다.

### 비스트리밍 Fallback

네트워크 환경이 SSE를 지원하지 않는 경우(프록시, 방화벽)를 대비한 일반 POST endpoint도 제공:

```
POST /api/saju/reading (비스트리밍, 전체 응답 한 번에)
GET  /api/saju/reading/stream (스트리밍, SSE)
```

---

## 7. 사주 프로필 저장 및 캐싱 전략

### 캐싱 아키텍처 (D-07)

동일 사주 + 분석타입 조합으로 캐싱하여 Claude API 비용을 절감한다.

**캐시 키 설계:**
```
saju:reading:{reading_type}:{pillars_hash}:{prompt_version}
```

- `reading_type`: "basic", "personality", "aptitude"
- `pillars_hash`: FourPillars를 SHA-256 해시한 값 (년주+월주+일주+시주)
- `prompt_version`: 현재 활성 프롬프트 버전 (v1.0 등)

**중요:** 사주팔자가 같으면(=같은 생년월일시) 분석 결과도 같아야 한다. 이것은 사주의 근본 원리이며, 캐싱을 자연스럽게 정당화한다. 단, 프롬프트 버전이 바뀌면 캐시를 무효화한다.

**캐시 흐름:**
```
1. 요청 도착 (사주 데이터 + 분석 타입)
2. Redis 캐시 키 조회
3. 캐시 HIT → 즉시 반환 (SSE가 아닌 일반 응답)
4. 캐시 MISS → Claude API 호출 → 결과를 Redis + PostgreSQL에 저장
```

**TTL 정책:**
- 기본 분석 (성격/적성/인생흐름): 30일 -- 변하지 않는 분석
- 프롬프트 버전 변경 시: 전체 캐시 무효화 (키에 버전 포함으로 자동 처리)

**Redis 사용:**
- Gateway: DB 0 (기존 -- 세션, rate limit)
- Backend: DB 1 (기존 설계) -- 사주 해석 캐싱은 여기에 저장
- 캐시 값 형식: JSON 직렬화된 AI 해석 텍스트 + 메타데이터

### 사주 프로필 저장

DB 스키마 `saju_profiles` 테이블에 사용자의 사주 분석 결과를 영구 저장:
- `pillars`: JSONB -- FourPillars 데이터
- `five_elements`: JSONB -- 오행 분석 결과
- `ten_gods`: JSONB -- 십신 분석 결과
- `base_interpretation`: TEXT -- AI 해석 (기본 분석)
- `interpretation_version`: VARCHAR -- 해석 생성에 사용된 프롬프트 버전

---

## 8. Flutter UI -- 만세력 조회 및 AI 해석 화면

### 만세력 조회 화면 (SAJU-05, D-08)

전통 표 형식으로 사주팔자를 시각화한다.

```
┌─────────────────────────────────────┐
│         나의 사주팔자                 │
├──────┬──────┬──────┬──────┬──────┤
│      │ 시주  │ 일주  │ 월주  │ 년주  │
├──────┼──────┼──────┼──────┼──────┤
│ 십신  │ 편인  │  -   │ 식신  │ 편인  │
├──────┼──────┼──────┼──────┼──────┤
│ 천간  │  庚   │  壬   │  丙   │  甲   │
│ (한글)│ (경)  │ (임)  │ (병)  │ (갑)  │
├──────┼──────┼──────┼──────┼──────┤
│ 지지  │  戌   │  午   │  寅   │  子   │
│ (한글)│ (술)  │ (오)  │ (인)  │ (자)  │
├──────┼──────┼──────┼──────┼──────┤
│ 오행  │ 金/土 │ 水/火 │ 火/木 │ 木/水 │
└──────┴──────┴──────┴──────┴──────┘

       오행 분포: 木2 火2 土1 金1 水2
```

### 오행 색상 (D-09: 모던 컬러)

전통 오방색의 현대적 변형:

| 오행 | 전통 오방색 | 모던 컬러 (제안) | Hex |
|------|-----------|----------------|-----|
| 木 (목) | 청색 | 청록 | #2E8B57 (SeaGreen) |
| 火 (화) | 적색 | 코럴 | #FF6B6B |
| 土 (토) | 황색 | 앰버 | #FFB347 |
| 金 (금) | 백색 | 슬레이트 | #B8C4D0 |
| 水 (수) | 흑색 | 인디고 | #4A6FA5 |

### AI 해석 결과 화면

```
┌─────────────────────────────────────┐
│ [만세력 표 -- 위 참조]               │
├─────────────────────────────────────┤
│                                     │
│  📝 성격 분석                        │
│  ─────────────                      │
│  당신의 사주를 보니, 壬水(임수)의      │
│  기운을 타고나셨습니다...             │
│  (SSE 스트리밍으로 글자가 순차 표시)   │
│                                     │
│  📝 적성 분석                        │
│  ─────────────                      │
│  식신(食神, 창의적 표현력)이          │
│  월주에 자리하고 있어...              │
│                                     │
│  📝 인생 흐름                        │
│  ─────────────                      │
│  현재 대운의 흐름을 보면...           │
│                                     │
│  💡 조언                             │
│  ─────────────                      │
│  ...                                │
│                                     │
└─────────────────────────────────────┘
```

### Flutter 화면 구조

```
features/
  saju/
    domain/
      saju_profile_model.dart     # 사주 프로필 데이터 모델 (freezed)
      saju_reading_model.dart     # AI 해석 결과 모델
      ten_god.dart                # 십신 enum
      five_element_balance.dart   # 오행 분포 모델
    data/
      saju_api_client.dart        # API 호출 (SSE 포함)
      saju_repository.dart        # 데이터 관리
    application/
      saju_reading_notifier.dart  # 분석 요청/상태 관리 (AsyncNotifier)
    presentation/
      manseryeok_screen.dart      # 만세력 조회 화면
      saju_reading_screen.dart    # AI 해석 결과 화면
      widgets/
        four_pillars_table.dart   # 사주팔자 표 위젯
        element_chart.dart        # 오행 분포 차트
        streaming_text.dart       # SSE 스트리밍 텍스트 위젯
```

---

## 9. 기술적 의존성 및 추가 필요 사항

### Rust workspace 변경 사항

**workspace Cargo.toml 추가:**
```toml
reqwest = { version = "0.12", features = ["json", "stream", "rustls-tls"] }
futures-util = "0.3"
async-stream = "0.3"
sha2 = "0.10"           # 캐시 키 해싱
```

**saju-engine Cargo.toml 추가:**
```toml
reqwest = { workspace = true }
futures-util = "0.3"
async-stream = "0.3"
tokio = { workspace = true }
redis = { workspace = true }
```

**saju-api Cargo.toml 추가:**
```toml
saju-engine = { workspace = true }  # 이미 있을 수 있음
axum-extra = { workspace = true, features = ["typed-header"] }
```

### Flutter 추가 패키지

없음 -- Dio의 stream 응답으로 SSE 처리 가능. freezed/json_serializable은 이미 존재.

### DB Migration 추가

`prompt_templates` 테이블 생성 (프롬프트 버전 관리).

### TS Gateway 변경

새로운 라우트 추가:
- `GET /api/saju/reading/stream` -- SSE 프록시
- `POST /api/saju/reading` -- 비스트리밍 fallback
- `GET /api/saju/manseryeok` -- 만세력 조회 (계산 결과만, AI 없음)

---

## 10. 위험 요소 및 완화 전략

### 높은 위험

| 위험 | 영향 | 완화 |
|------|------|------|
| Claude API 할루시네이션 | 사주 이론에 맞지 않는 해석 | Structured fact injection + 응답 검증 + Phase 10 A/B 테스트 |
| Claude API 다운타임 | 서비스 전체 장애 | 캐시 fallback + 에러 UI (계산 결과는 표시, 해석 불가 안내) |
| 용신 결정의 부정확성 | 해석 전체가 틀어짐 | AI에게 위임 (오행 데이터만 제공, 판단은 AI) |

### 중간 위험

| 위험 | 영향 | 완화 |
|------|------|------|
| SSE 스트리밍 중간 끊김 | UX 저하 | 비스트리밍 fallback endpoint + 재연결 로직 |
| 프롬프트 토큰 초과 | 비용 증가 | max_tokens 제한 + 프롬프트 길이 모니터링 |
| 동일 사주 다른 해석 | 사용자 혼란 (QA-04) | Redis 캐싱으로 일관성 보장 |

### 낮은 위험

| 위험 | 영향 | 완화 |
|------|------|------|
| Redis 캐시 장애 | 비용 증가 (캐시 미스) | DB fallback + fail-open 전략 |
| 지장간 데이터 오류 | 오행 분석 부정확 | 전문가 검증 데이터 사용 + 단위 테스트 |

---

## 11. 구현 순서 권장

Phase 5를 아래 순서로 plan 분할하는 것을 권장한다:

1. **십신/오행/지장간 분석 모듈** (순수 Rust, AI 없음)
   - `analysis/` 모듈 구현
   - TenGod enum, 십신 결정 함수, 오행 균형 분석, 지장간 데이터
   - 단위 테스트 충분히 작성 (사주 계산과 동일한 검증 수준)

2. **Claude API 클라이언트** (Rust)
   - `ai/` 모듈 구현
   - reqwest 기반 HTTP 클라이언트 (스트리밍 + 비스트리밍)
   - Retry, timeout, circuit breaker
   - 응답 파싱 및 기본 검증

3. **프롬프트 템플릿 시스템** (Rust + DB)
   - `prompts/` 모듈 구현
   - 모듈식 프롬프트 빌더 (system + data + instruction)
   - DB migration (prompt_templates 테이블)
   - 초기 프롬프트 시딩

4. **Rust API 엔드포인트** (SSE + 일반)
   - saju-api에 reading 라우트 추가
   - SSE 스트리밍 엔드포인트
   - Redis 캐싱 통합
   - saju_profiles 저장

5. **TS Gateway 라우트** (SSE 프록시)
   - /api/saju/reading 라우트
   - SSE 투명 프록시
   - 인증/rate limit 적용

6. **Flutter 만세력 + 해석 화면**
   - 사주팔자 표 위젯
   - 오행 분포 차트
   - SSE 스트리밍 텍스트 위젯
   - 화면 통합

7. **통합 테스트 + 검증**
   - E2E 흐름 테스트
   - 캐싱 동작 검증
   - 에러/fallback 시나리오

---

*Research completed: 2026-03-27*
*Covers: SAJU-01, SAJU-05, SAJU-06, SAJU-07*
*Dependencies: Phase 3 (만세력 engine), Phase 4 (cycles), Phase 1-2 (infra, auth)*
