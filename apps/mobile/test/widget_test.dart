import 'package:flutter/material.dart';
import 'package:flutter_riverpod/flutter_riverpod.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:saju_app/main.dart';

void main() {
  testWidgets('App renders without error', (WidgetTester tester) async {
    await tester.pumpWidget(
      const ProviderScope(
        child: SajuApp(),
      ),
    );

    // Verify the app renders
    expect(find.byType(MaterialApp), findsOneWidget);
  });

  testWidgets('Home screen shows app title', (WidgetTester tester) async {
    await tester.pumpWidget(
      const ProviderScope(
        child: SajuApp(),
      ),
    );

    // Verify home screen content
    await tester.pumpAndSettle();
    expect(find.text('사주천명 - Home'), findsOneWidget);
  });
}
