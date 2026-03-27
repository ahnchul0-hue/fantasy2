import 'dart:convert';

/// Represents a single Server-Sent Event.
class SseEvent {
  final String event;
  final String data;

  const SseEvent({required this.event, required this.data});

  @override
  String toString() => 'SseEvent(event: $event, data: $data)';
}

/// Parse an SSE stream from a [Stream<List<int>>] (Dio ResponseType.stream).
///
/// SSE format:
/// ```
/// event: saju_data
/// data: {"year": {...}, ...}
///
/// event: interpretation
/// data: 당신의 사주에 따르면...
///
/// event: done
/// data:
/// ```
///
/// Handles multi-byte UTF-8 correctly by buffering incomplete lines.
/// Unknown event types are yielded as-is for forward compatibility.
Stream<SseEvent> parseSseStream(Stream<List<int>> byteStream) async* {
  String buffer = '';
  String? currentEvent;
  String? currentData;

  await for (final bytes in byteStream) {
    buffer += utf8.decode(bytes);
    final lines = buffer.split('\n');
    buffer = lines.removeLast(); // Keep incomplete line in buffer

    for (final line in lines) {
      if (line.startsWith('event: ')) {
        currentEvent = line.substring(7).trim();
      } else if (line.startsWith('data: ')) {
        currentData = line.substring(6);
      } else if (line == 'data:') {
        // Empty data field
        currentData = '';
      } else if (line.isEmpty && currentEvent != null) {
        // Empty line terminates the event
        yield SseEvent(event: currentEvent, data: currentData ?? '');
        currentEvent = null;
        currentData = null;
      }
    }
  }

  // Flush any remaining event at stream end
  if (currentEvent != null) {
    yield SseEvent(event: currentEvent, data: currentData ?? '');
  }
}
