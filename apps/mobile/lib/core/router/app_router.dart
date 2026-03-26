import 'package:flutter/material.dart';
import 'package:go_router/go_router.dart';

final GoRouter appRouter = GoRouter(
  initialLocation: '/',
  routes: [
    GoRoute(
      path: '/',
      name: 'home',
      builder: (BuildContext context, GoRouterState state) => const Scaffold(
        body: Center(
          child: Text('사주천명 - Home'),
        ),
      ),
    ),
  ],
);
