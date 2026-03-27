import 'package:flutter/material.dart';

/// Animated blinking cursor shown at the end of streaming text.
///
/// Renders a "▌" character that blinks at 530ms intervals.
class BlinkingCursor extends StatefulWidget {
  const BlinkingCursor({super.key});

  @override
  State<BlinkingCursor> createState() => _BlinkingCursorState();
}

class _BlinkingCursorState extends State<BlinkingCursor>
    with SingleTickerProviderStateMixin {
  late AnimationController _controller;
  late Animation<double> _opacity;

  @override
  void initState() {
    super.initState();
    _controller = AnimationController(
      vsync: this,
      duration: const Duration(milliseconds: 530),
    )..repeat(reverse: true);
    _opacity = Tween<double>(begin: 0.0, end: 1.0).animate(_controller);
  }

  @override
  void dispose() {
    _controller.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return FadeTransition(
      opacity: _opacity,
      child: Text(
        '\u258C', // ▌
        style: TextStyle(
          fontSize: 16,
          color: Theme.of(context).colorScheme.primary,
        ),
      ),
    );
  }
}

/// Displays text that appears to stream in, with a blinking cursor
/// while content is still being received.
///
/// Used for AI interpretation text from SSE streaming.
class StreamingText extends StatelessWidget {
  /// The current text to display (grows incrementally during streaming).
  final String text;

  /// Whether new text is still being received.
  final bool isStreaming;

  const StreamingText({
    super.key,
    required this.text,
    this.isStreaming = false,
  });

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);

    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        if (text.isNotEmpty)
          SelectableText(
            text,
            style: theme.textTheme.bodyLarge?.copyWith(
              height: 1.7,
            ),
          ),
        if (isStreaming) ...[
          const SizedBox(height: 4),
          const BlinkingCursor(),
        ],
      ],
    );
  }
}
