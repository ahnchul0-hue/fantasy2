# Pitfalls Research

**Domain:** AI-powered Korean fortune-telling (사주) mobile app
**Researched:** 2026-03-26
**Confidence:** HIGH

## Critical Pitfalls

### Pitfall 1: AI Hallucination in 사주 Interpretations

**What goes wrong:**
The AI generates plausible-sounding but theoretically incorrect 사주 interpretations. For example, it might assign wrong 오행 (Five Elements) interactions, misidentify 용신 (favorable element), invert 형충파해 (clash/harm) relationships, or fabricate nonexistent 신살 (symbolic stars). Users with even basic 사주 knowledge will immediately lose trust, and word spreads fast in Korean fortune-telling communities.

**Why it happens:**
LLMs are trained on general text, not structured 사주 calculation logic. 사주 requires deterministic computation (만세력 calendar lookup, 천간지지 mapping, 대운/세운 progression) followed by interpretive reasoning. Models conflate the two, generating "creative" interpretations instead of deriving them from correct pillar calculations. Prompt engineering alone cannot fix arithmetic errors in calendar conversion.

**How to avoid:**
- Separate computation from interpretation: build a deterministic 사주 engine (만세력 lookup, 사주팔자 calculation, 대운/세운 derivation) in Rust, then feed the verified structural data into the LLM for interpretation only.
- Never let the LLM calculate 천간, 지지, or 오행 relationships; pass them as structured input.
- Implement a validation layer that checks LLM output against the computed 사주 structure (e.g., if the engine says 화 is 용신, reject any interpretation recommending 수).
- Use the expert A/B testing system from day one with a corpus of known-correct interpretations.

**Warning signs:**
- LLM output mentions 천간/지지 that don't match the input birth data.
- Contradictions within a single reading (e.g., "화가 강하다" then "화를 보충해야 한다").
- Expert reviewers flag >10% of interpretations as theoretically incorrect.
- User complaints mentioning "다른 사주 앱과 결과가 다르다" (results differ from other apps).

**Phase to address:**
Phase 1 (Foundation) -- the deterministic 사주 engine must be built before any AI interpretation layer. This is the core value proposition.

---

### Pitfall 2: Incorrect 만세력 (Ten-Thousand-Year Calendar) Implementation

**What goes wrong:**
The birth time to 사주팔자 conversion produces wrong pillars. Even a one-hour error changes the 시주 (hour pillar), and a date boundary error near midnight or around 절기 (solar terms) changes the 월주 (month pillar) or even 연주 (year pillar). Every downstream interpretation becomes invalid.

**Why it happens:**
사주 uses the lunar-solar hybrid calendar with 절기 boundaries, not Gregorian month boundaries. The year changes at 입춘 (Start of Spring, ~Feb 4), not January 1. The month changes at each 절기, not the 1st. The 시주 uses 12 two-hour blocks (자시 starts at 23:00, not 00:00, and there's debate about 야자시). Timezone handling for Korean births (KST, historically JST before 1961) adds another layer. Most developers underestimate this complexity.

**How to avoid:**
- Use a verified 만세력 dataset rather than computing from astronomical formulas. Cross-reference with at least two established Korean 만세력 sources (e.g., published 만세력 books, established Korean 사주 APIs).
- Handle timezone transitions: KST (UTC+9) for modern births, JST (UTC+9 but different DST history) for births during Japanese occupation, and the brief KST+8:30 period (1954-1961).
- Explicitly handle 자시 (23:00-01:00) crossing midnight -- the day pillar may or may not change depending on which 자시 convention the app follows. Make this a conscious design decision and document it.
- Build a test suite of 1,000+ known birth dates with verified 사주팔자 from established sources.

**Warning signs:**
- QA finds pillar mismatches when comparing with established 사주 services (e.g., 청월당).
- Users born near 절기 boundaries or midnight get different results than expected.
- 대운 start age calculations don't match reference sources.

**Phase to address:**
Phase 1 (Foundation) -- this is the computational bedrock. Must be correct and exhaustively tested before any feature work.

---

### Pitfall 3: Apple/Google IAP Compliance Violations Leading to App Rejection

**What goes wrong:**
App Store or Google Play rejects the app, or worse, approves it then removes it weeks later. Common triggers: the app appears to offer "real" fortune-telling as a guaranteed service (violating content policies), the subscription auto-renewal terms aren't clearly displayed, the app uses third-party payment to avoid the 30% commission, or the free tier is too restrictive (Apple requires meaningful free functionality).

**Why it happens:**
Fortune-telling apps exist in a gray area of app store policies. Apple specifically scrutinizes apps that could be seen as predatory (targeting vulnerable users with expensive subscriptions for supernatural claims). Korean app store reviewers are particularly strict about 구독 (subscription) UX patterns. The 4-tier pricing model (무료/건별/일반구독/프리미엄) adds complexity to IAP implementation.

**How to avoid:**
- Include clear disclaimers that the service is "for entertainment purposes" (오락 목적) prominently in the app and in App Store metadata.
- For subscriptions: display price, billing period, auto-renewal terms, and cancellation instructions on the same screen as the purchase button (both Apple and Google require this).
- The free tier must provide genuine value -- 1-3 lines of 운세 is borderline. Consider making it slightly more generous or adding a daily free feature to satisfy "meaningful free experience" requirements.
- 건별 결제 (per-use purchase) should use consumable IAP, not unlockables. Map each product type carefully to Apple/Google's IAP categories.
- Never mention alternative payment methods or link to external payment pages from within the app.
- Budget 2-4 weeks for initial App Store review cycles; fortune-telling apps often get extra scrutiny.

**Warning signs:**
- App Store rejection citing "Guideline 3.1.1" (IAP requirements) or "Guideline 1.4.2" (misleading users).
- Google Play rejection citing "Payments policy" or "Misleading claims."
- Review notes asking for "entertainment disclaimer" or "subscription transparency."

**Phase to address:**
Phase 2 (Monetization/Payment) -- but IAP architecture decisions must be made in Phase 1 design. Consult Apple/Google guidelines before designing the subscription flow.

---

### Pitfall 4: Treating 사주 as Generic Horoscope Content

**What goes wrong:**
The app produces vague, Barnum-effect-style fortunes ("이번 달 중요한 결정을 내릴 수 있습니다") that could apply to anyone. Korean users familiar with 사주 expect specific references to their 오행 balance, 천간 interactions, current 대운/세운 influences, and actionable advice tied to their unique pillar structure. Generic output kills retention immediately.

**Why it happens:**
Developers unfamiliar with 사주 theory treat it like Western horoscope content generation -- personality blurbs and generic monthly forecasts. They don't realize that a legitimate 사주 reading must reference the specific 팔자 structure: which 오행 is excessive or deficient, what the 대운 transition means, how the current 세운 interacts with the natal chart. Without this specificity, the product is indistinguishable from dozens of low-quality fortune apps.

**How to avoid:**
- Every interpretation must reference specific elements from the user's computed 사주: their 일간 (day stem), 용신, current 대운/세운, and relevant 신살.
- Build interpretation templates that are parameterized by 사주 structural data, not generic fortune text.
- Hire or consult with at least one practicing 역학가 (Korean fortune-teller) during prompt engineering and validation phases.
- Benchmark output quality against 청월당 -- their interpretations reference specific pillar interactions, not generic advice.
- The A/B testing system should measure specificity as a dimension: does the output reference the user's actual 사주 structure?

**Warning signs:**
- Interpretations read the same for different 사주 structures (swap two users' results and neither would notice).
- Expert reviewers say outputs are "맞는 말이지만 누구에게나 해당" (correct but applies to everyone).
- Low retention after first reading -- users don't come back because the first result felt generic.

**Phase to address:**
Phase 1 (AI Interpretation Layer) -- prompt engineering and interpretation architecture must enforce specificity from the start.

---

### Pitfall 5: Subscription Pricing Misalignment with Korean Market

**What goes wrong:**
월 15,000원 (일반) / 월 30,000원 (프리미엄) pricing fails to convert. Korean mobile users are accustomed to 사주 readings priced at 5,000-15,000원 as one-time purchases (청월당 model). A recurring subscription at 15,000원/month faces resistance because users see fortune-telling as an occasional need, not a daily utility. The 건별 1,000-2,000원 tier cannibalizes the subscription because most users only need 1-2 readings per month.

**Why it happens:**
The subscription model assumes daily engagement (오늘의 운세), but daily horoscope content has low perceived value in Korean 사주 culture -- serious 사주 users want deep readings 1-2 times per year, not daily snippets. The pricing was likely benchmarked against general subscription apps rather than the 사주 market specifically.

**How to avoid:**
- Validate pricing with user research before committing. Run a pricing survey or offer beta pricing tiers.
- Consider a hybrid model: generous 건별 pricing for deep readings (3,000-5,000원 per full 사주 analysis) with a lightweight subscription (5,000-9,900원/month) for daily/monthly 운세 + discounted 건별 readings.
- Make the subscription value proposition about convenience and volume discount, not access gating.
- Track 건별 vs. subscription conversion rates from day one and be prepared to adjust.
- Study 청월당's pricing model closely -- they succeeded with per-reading pricing, not subscriptions.

**Warning signs:**
- Subscription trial-to-paid conversion rate below 5%.
- Most revenue comes from 건별 purchases, subscription is underperforming.
- High subscription churn after month 1 (users got the reading they wanted and cancel).
- App Store reviews complaining about subscription price.

**Phase to address:**
Phase 2 (Monetization) -- but pricing hypotheses should be formulated in Phase 1 research. Build the payment system flexible enough to adjust tiers without app updates.

---

### Pitfall 6: AI-Generated Image Style Inconsistency

**What goes wrong:**
The 웹툰식 이미지 generated by nano banana (or any image AI) vary wildly in style, quality, and cultural appropriateness across sessions. Characters look different each time, color palettes clash, the art style drifts between Korean 웹툰, Japanese manga, and Western cartoon aesthetics. Lottie animations generated from inconsistent source art look jarring.

**Why it happens:**
Image generation models don't maintain style consistency across prompts without careful control. "웹툰 style" is vague -- Korean 웹툰 encompasses everything from 네이버 웹툰 romance style to 카카오 action manhwa. Without a locked style guide with reference images, seed control, and potentially fine-tuned models, each generation is a roll of the dice.

**How to avoid:**
- Define a precise visual style guide before any image generation: specific 웹툰 substyle, color palette (5-7 colors), line weight, character proportions, background treatment.
- Pre-generate a fixed set of character assets and scene templates rather than generating images on-the-fly per user. Use AI generation for the asset creation pipeline, not for real-time per-request generation.
- For Lottie animations: create the base illustrations first, then animate them. Don't try to generate animated content directly from AI.
- Build a visual QA pipeline: every generated image passes through style consistency checks before being added to the asset library.
- Consider hiring a Korean 웹툰 artist for the base character designs and style reference, then use AI to extend the asset library under that style.

**Warning signs:**
- QA team can visually distinguish which images were generated in different sessions.
- User feedback mentions the app feeling "불통일" (inconsistent) or "조잡" (cheap).
- Lottie animations feel disconnected from static illustrations.

**Phase to address:**
Phase 1 (Design System) -- visual style must be locked before any asset production begins. Image generation pipeline belongs in Phase 2 (Content Production).

---

### Pitfall 7: User Trust Destruction Through Contradictory Readings

**What goes wrong:**
A user checks their fortune twice and gets contradictory results. Or their 기본운세 says one thing but 오늘의 운세 contradicts it. Or their 궁합 result changes when they re-enter the same birth data. Trust in AI-generated fortunes is already fragile; a single contradiction can permanently lose a user.

**Why it happens:**
LLM outputs are non-deterministic by default (temperature >0). Different prompt formulations for different features (기본운세 vs. 오늘의 운세 vs. 질문형) produce uncoordinated results. There's no shared "user interpretation state" that ensures consistency across features. Caching strategies may not account for the same query returning different results.

**How to avoid:**
- Cache and persist the core 사주 interpretation for each user. The 기본운세 (personality, life direction) should be generated once and stored, not regenerated each time.
- Build a "사주 profile" layer: a structured representation of the user's 사주 characteristics that all features reference. 오늘의 운세 is layered on top of this stable profile, not generated independently.
- Use low temperature (0.1-0.3) for 사주 interpretation and include the stored profile in the context for all subsequent readings.
- Implement consistency checks: before returning 오늘의 운세, validate it doesn't contradict the stored 기본운세 interpretation.
- For 궁합: deterministic for the same pair of birth data. Cache and return the same result.

**Warning signs:**
- QA finds different outputs for the same birth data across multiple requests.
- User complaints about "어제와 다른 말" (different from yesterday).
- 기본운세 and 오늘의 운세 give contradictory advice about the same topic (e.g., career).

**Phase to address:**
Phase 1 (Architecture) -- the "사주 profile" persistence layer and consistency architecture must be designed upfront, not patched in later.

---

### Pitfall 8: Cultural Insensitivity in AI-Generated Content

**What goes wrong:**
The AI generates content that violates Korean cultural taboos or expectations around fortune-telling. Examples: being too bluntly negative ("이혼할 운명입니다"), making health predictions that could cause panic, using overly casual 반말 instead of appropriate 존댓말, referencing 사주 concepts with Chinese/Japanese terminology instead of Korean terms, or generating content that feels like a translated Western horoscope.

**Why it happens:**
LLMs trained on multilingual data mix cultural contexts. Korean 사주 practitioners follow specific communication norms: negative outcomes are conveyed euphemistically ("조심할 필요가 있습니다" not "나쁩니다"), health topics require extreme care, and the language register must be respectful and warm. The AI doesn't inherently understand these conventions.

**How to avoid:**
- Build a comprehensive content policy for 사주 interpretation output:
  - Never make absolute negative predictions about health, death, divorce, or financial ruin.
  - Always frame challenges as "주의할 시기" (period requiring caution) with actionable advice.
  - Use consistent 존댓말 (formal polite Korean) throughout.
  - Use Korean 사주 terminology (오행, 천간, 지지) not Chinese pinyin or Japanese readings.
- Implement output filtering: scan for blacklisted phrases and negative absolutes before displaying to users.
- Have a Korean 역학가 review the prompt system instructions for cultural appropriateness.
- Test with Korean-speaking QA testers who understand both the language nuances and fortune-telling culture.

**Warning signs:**
- Expert reviewers flag content as "too direct" or "culturally inappropriate."
- User complaints about feeling scared or upset after a reading.
- Mixed language register within a single reading (존댓말/반말 inconsistency).
- Terminology that sounds "번역체" (translated/unnatural Korean).

**Phase to address:**
Phase 1 (Prompt Engineering) -- content policy and output filtering must be established before any user-facing interpretation is served.

---

### Pitfall 9: Rust Backend Complexity Slowing Iteration Speed

**What goes wrong:**
Development velocity grinds to a halt because every API change requires fighting the Rust borrow checker, recompiling, and managing complex async patterns. The TypeScript API gateway becomes a thin passthrough that adds latency without adding value. The team spends more time on Rust plumbing than on 사주 features.

**Why it happens:**
Rust is excellent for performance-critical, correctness-critical systems but has a steep learning curve and slower iteration speed compared to TypeScript/Python. For an AI 사주 app where the heavy lifting is done by LLM API calls, the backend is mostly I/O-bound (database queries, API calls to Claude, serving cached results). Rust's strengths (memory safety, zero-cost abstractions) don't meaningfully differentiate here vs. TypeScript or Go.

**How to avoid:**
- Be deliberate about what goes in Rust vs. TypeScript. Put the deterministic 사주 engine (만세력, 팔자 calculation, 오행 analysis) in Rust -- this is computation-heavy, correctness-critical, and benefits from Rust's type system. Keep the API layer, auth, payment integration, and LLM orchestration in TypeScript where iteration is faster.
- If the TypeScript gateway is just a proxy, question whether it's needed -- consider putting the API directly in Rust (using Axum/Actix) or putting everything in TypeScript with the 사주 engine as a Rust library via WASM or FFI.
- Set up fast feedback loops: use `cargo watch` for Rust development, invest in compilation caching, keep the Rust codebase focused and small.

**Warning signs:**
- Feature delivery slowing because "the Rust part takes longer."
- The TypeScript gateway has no meaningful logic -- it's just a passthrough.
- Backend changes require touching both Rust and TypeScript for a single feature.
- Team members avoiding backend changes because of Rust complexity.

**Phase to address:**
Phase 1 (Architecture) -- the Rust/TypeScript boundary must be clearly defined. Decide what each layer owns before writing code.

---

### Pitfall 10: Neglecting 사주 Edge Cases That Power Users Will Test

**What goes wrong:**
The app handles common cases but breaks on edge cases that knowledgeable users will deliberately test: 공망 (Void), 양인 (Yang Blade), 역마 (Travel Star), 화개 (Canopy Star), 도화 (Peach Blossom), and other 신살. Missing these doesn't just produce incomplete readings -- it signals to 사주 enthusiasts that the app is shallow, killing word-of-mouth among the exact audience that would be power users and evangelists.

**Why it happens:**
Developers implement the basics (천간, 지지, 오행 balance) but treat 신살 and advanced concepts as "nice-to-have." In reality, Korean 사주 consumers expect at least the major 신살 and 대운/세운 interactions. Skipping them is like building a calculator that can add but not multiply.

**How to avoid:**
- Define a minimum 사주 feature set with a practicing 역학가:
  - Must-have for v1: 오행 balance, 용신, 대운/세운, 형충파해, major 신살 (공망, 역마, 도화, 화개, 양인)
  - Can defer to v2: 자미두수, 기문둔갑, advanced 신살 combinations
- Build the 사주 engine to be extensible: adding new 신살 should be adding a calculation rule, not refactoring the engine.
- Create a comprehensive test matrix of 사주 structures that exercise each 신살 and interaction type.

**Warning signs:**
- 사주 enthusiast beta testers say the app "기본만 있다" (only has basics).
- Comparison reviews against competitors highlight missing features.
- The 사주 engine can't be extended without major refactoring.

**Phase to address:**
Phase 1 (사주 Engine) -- the engine architecture must accommodate all major 사주 concepts even if interpretation for some is deferred to later phases.

---

## Technical Debt Patterns

| Shortcut | Immediate Benefit | Long-term Cost | When Acceptable |
|----------|-------------------|----------------|-----------------|
| Hardcoding 만세력 data for recent years only (1950-2050) | Faster initial implementation | Users born before 1950 get errors; extending the range later requires data pipeline work | MVP only, with clear error handling for out-of-range dates |
| Using high LLM temperature for "more interesting" readings | Outputs feel varied and engaging | Contradictions between readings, inconsistency complaints, trust erosion | Never -- use low temperature + structured variation through prompt design |
| Skipping 사주 profile persistence (regenerate each time) | Simpler architecture, no profile storage needed | Contradictory readings, wasted API tokens on re-generation, no personalization continuity | Never -- this is the #1 trust killer |
| One-size-fits-all prompt for all 사주 features | Faster prompt development | 궁합, 오늘운세, 질문형 all feel samey; can't optimize each independently | First 2 weeks of development only, then specialize |
| Generating images on-the-fly per request | No need for asset management pipeline | Inconsistent visuals, slow response times, high API costs, style drift | Never for user-facing content -- use pre-generated asset library |
| Storing 사주 data as unstructured text instead of structured schema | Faster initial data modeling | Can't query, compare, or validate 사주 data programmatically; blocks 궁합 and advanced features | Never -- structured 사주 data is the foundation |

## Integration Gotchas

| Integration | Common Mistake | Correct Approach |
|-------------|----------------|------------------|
| Claude API (interpretation) | Sending raw birth date and expecting correct 사주 calculation | Compute 사주팔자 deterministically in Rust, send structured pillar data + interpretation instructions to Claude |
| Apple App Store IAP | Using non-renewable subscriptions for monthly plans | Use auto-renewable subscriptions (SKProduct) with proper StoreKit 2 integration; handle grace periods, billing retry, and family sharing |
| Google Play Billing | Not handling `PENDING` purchase states | Implement full purchase lifecycle including pending transactions (common with carrier billing in Korea), acknowledge all purchases within 3 days |
| nano banana (image generation) | Generating images at request time within user flow | Pre-generate and curate an asset library; serve cached images; use generation as a batch offline pipeline |
| Flutter + Rust (FFI) | Building a REST API when the Rust code runs on the same device | For on-device 사주 calculation, use `flutter_rust_bridge` for direct FFI; REST API only for server-side operations |
| 만세력 data source | Implementing astronomical calculations from scratch | Use verified 만세력 lookup tables from established Korean sources; validate against 3+ independent references |
| Push notifications (daily 운세) | Sending generic push content | Personalize push notifications with the user's 일간 and today's 운세 hint; generic pushes get muted within a week |

## Performance Traps

| Trap | Symptoms | Prevention | When It Breaks |
|------|----------|------------|----------------|
| LLM API call per page view | 3-10 second load times for fortune pages | Cache all generated interpretations; only call LLM for first generation or daily content refresh | Day 1 -- even a few concurrent users will notice |
| Unbounded 사주 interpretation length | Token costs spike, response times vary 2-15 seconds | Set max_tokens per feature type; 오늘운세: 300 tokens, 기본운세: 1500 tokens, 궁합: 1000 tokens | At 1,000+ daily active users, API costs become unsustainable |
| Image assets loaded synchronously | App startup takes 5+ seconds, pages flash with placeholder art | Lazy-load images, use progressive loading, cache aggressively with proper CDN | At 50+ images in the asset library |
| No query deduplication for concurrent identical requests | Same 사주 gets computed/interpreted multiple times simultaneously | Request deduplication with in-flight request caching (especially for popular birth dates shared on social media) | When the app gets social media attention and many users try the same celebrity birth date |
| Full 사주 recomputation on every feature access | Unnecessary CPU usage, increased latency on each page | Compute 사주팔자 once at profile creation, store structured data, reference it for all features | At 10,000+ stored profiles with multiple feature accesses per session |
| Lottie animations not optimized for mobile | Battery drain, frame drops on mid-range Android devices | Use bodymovin optimization, limit simultaneous animations to 2-3, test on budget Android devices (Galaxy A series) | Immediately on Android devices with <4GB RAM |

## Security Mistakes

| Mistake | Risk | Prevention |
|---------|------|------------|
| Storing birth dates + names without encryption | PII breach exposes sensitive personal data; birth datetime is considered sensitive in Korean culture | Encrypt birth data at rest (AES-256), hash for lookups; comply with Korean 개인정보보호법 (PIPA) |
| Exposing 사주 calculation logic in client-side code | Competitors reverse-engineer the 사주 engine; users manipulate inputs for desired results | Keep 사주 engine server-side; client receives only interpreted results, never raw calculation data |
| No rate limiting on LLM-powered endpoints | API cost explosion from abuse; a single malicious user could run up thousands of dollars in Claude API costs | Per-user rate limits aligned with subscription tier; global rate limiting; anomaly detection on API spend |
| Logging full 사주 readings in plaintext | Sensitive fortune content in logs; potential PIPA violation if birth data is included | Log only metadata (request ID, feature type, response time); never log birth data or interpretation content in production |
| IAP receipt validation only on client | Users bypass payment using modified APKs or receipt spoofing | Server-side receipt validation with Apple/Google APIs; never trust client-reported purchase status |
| Sharing 사주 results via deep links with embedded data | Shared URLs expose personal fortune data to anyone with the link | Share links reference a server-stored result ID with access controls; never embed 사주 data in URLs |

## UX Pitfalls

| Pitfall | User Impact | Better Approach |
|---------|-------------|-----------------|
| Asking for exact birth time upfront as required field | 40-60% of Korean users don't know their exact birth time; mandatory field causes abandonment | Make birth time optional with clear UX ("모르면 건너뛰기"); provide interpretation with disclaimer about reduced accuracy when time is unknown |
| Showing paywall before any value | Users uninstall immediately; especially problematic with Korean users who distrust AI fortune-telling | Show a meaningful free reading first (at least the 오행 balance overview), then upsell for detailed interpretation |
| Delivering fortune results as a wall of text | Users skim, miss key insights, feel overwhelmed | Use the 웹툰 카드 format: break interpretations into visual cards with one insight per card, swipeable with illustrations |
| Using academic 사주 terminology without explanation | Casual users don't understand 천간, 지지, 용신 | Provide two layers: a plain-language summary ("당신은 불의 기운이 강합니다") with expandable detail sections using proper terms for enthusiasts |
| Identical UX for all 4 pricing tiers | Free users feel restricted; premium users don't feel the upgrade was worth it | Visually differentiate the experience: free gets basic cards, 건별 gets animated cards, subscription gets full 웹툰 narrative experience with Lottie animations |
| No onboarding that explains what 사주 is | Users unfamiliar with 사주 don't understand what they're getting | Provide a 30-second visual onboarding (웹툰 style) explaining 사주 basics: "태어난 시간에 담긴 당신의 이야기" |

## "Looks Done But Isn't" Checklist

- [ ] **사주 Engine:** Often missing 절기 boundary handling -- verify by testing births on Feb 3-5 (입춘), and on each 절기 transition date
- [ ] **궁합 Feature:** Often missing bidirectionality -- verify A+B and B+A return the same result
- [ ] **Subscription IAP:** Often missing renewal failure handling -- verify grace period behavior when payment method fails
- [ ] **오늘의 운세:** Often missing timezone handling for the date boundary -- verify the 운세 changes at Korean midnight (KST), not server timezone
- [ ] **Free tier:** Often missing meaningful content -- verify a non-paying user gets enough value to understand what they'd pay for
- [ ] **Push notifications:** Often missing unsubscribe compliance -- verify Korean 정보통신망법 opt-out requirements are met
- [ ] **Image assets:** Often missing dark mode variants -- verify 웹툰 images look correct on both light and dark backgrounds
- [ ] **사주 Profile persistence:** Often missing deletion capability -- verify users can delete their data per Korean PIPA requirements
- [ ] **A/B test infrastructure:** Often missing statistical significance tracking -- verify you're not shipping prompt changes based on <100 expert reviews
- [ ] **Content filtering:** Often missing negative fortune guardrails -- verify the AI cannot output "죽을 수 있다," "이혼한다," or similarly absolute negative predictions
- [ ] **시주 (hour pillar):** Often missing 야자시 handling -- verify births at 23:00-23:59 are handled according to chosen convention, with user-facing disclosure

## Recovery Strategies

| Pitfall | Recovery Cost | Recovery Steps |
|---------|---------------|----------------|
| Wrong 만세력 calculations shipped to production | HIGH | Recompute all stored 사주 profiles; notify affected users; re-generate all cached interpretations; publish correction notice |
| AI hallucination patterns discovered after launch | MEDIUM | Identify affected interpretation categories; add targeted validation rules; re-generate affected cached results; expand expert review coverage |
| App Store rejection for IAP compliance | MEDIUM | Review rejection reason; update subscription UX to match specific guideline cited; resubmit with detailed appeal notes; budget 1-2 week delay |
| Contradictory reading complaints from users | HIGH | Implement profile persistence and consistency layer retroactively; re-generate all stored interpretations from the stable profile; reach out to affected users with corrected readings |
| Subscription pricing not converting | LOW | A/B test new pricing tiers server-side (no app update needed if pricing is server-configured); introduce promotional pricing; shift emphasis to 건별 model if subscriptions fail |
| Image style inconsistency noticed by users | MEDIUM | Commission a human artist to create style reference sheets; regenerate all assets under strict style control; may require replacing 50-100+ images |
| Cultural insensitivity complaints | HIGH | Immediate content review and filtering update; public apology if serious; engage Korean 역학가 for full content audit; may require regenerating all prompt templates |

## Pitfall-to-Phase Mapping

| Pitfall | Prevention Phase | Verification |
|---------|------------------|--------------|
| AI Hallucination in 사주 Interpretations | Phase 1: Foundation | Expert blind test: <5% error rate on 100+ interpretations |
| Incorrect 만세력 Implementation | Phase 1: Foundation | 1,000+ test cases matching 3 independent reference sources |
| Apple/Google IAP Compliance | Phase 1: Design + Phase 2: Payment | Successful App Store/Play Store review on first or second submission |
| Generic Horoscope Content | Phase 1: Prompt Engineering | Expert review confirms outputs reference specific 사주 structural data in >90% of readings |
| Subscription Pricing Misalignment | Phase 1: Research + Phase 2: Monetization | Trial-to-paid conversion >5%; subscription churn <20%/month |
| Image Style Inconsistency | Phase 1: Design System | Visual consistency audit passes -- random sample of 20 images feels like one app |
| Contradictory Readings | Phase 1: Architecture | Same birth data produces consistent core interpretation across 10 consecutive requests |
| Cultural Insensitivity | Phase 1: Content Policy | Korean 역학가 approves content guidelines; output filter catches 100% of blacklisted phrases in test suite |
| Rust Backend Complexity | Phase 1: Architecture | Clear Rust/TS boundary documented; feature velocity not blocked by backend changes |
| Missing 사주 Edge Cases | Phase 1: 사주 Engine Design | Engine handles all major 신살; extensible for new rules without refactoring |

## Sources

- Korean App Store rejection patterns for fortune-telling/spirituality apps (Apple Guidelines 1.4.2, 3.1.1, 5.6)
- Google Play Developer Policy on misleading claims and billing
- Korean 개인정보보호법 (PIPA) requirements for birth date and personal data handling
- 사주 theory references: standard 만세력 calculation methodology, 신살 catalog
- 청월당 (cheongwoldang.com) product analysis as market benchmark
- Common patterns in Korean AI fortune-telling app reviews (App Store, Google Play)
- StoreKit 2 and Google Play Billing Library v6 documentation for subscription implementation
- Flutter-Rust integration patterns (flutter_rust_bridge documentation)

---
*Pitfalls research for: AI-powered Korean fortune-telling (사주) mobile app*
*Researched: 2026-03-26*
