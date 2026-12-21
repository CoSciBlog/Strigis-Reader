# Contributing

Read [AGENTS.md](AGENTS.md), the [product context](docs/PROJECT_CONTEXT.md), [roadmap](docs/ROADMAP.md) and [development log](docs/DEVELOPMENT_LOG.md). Confirm the stage before expanding scope.

1. Branch from the current base and follow [the build guide](docs/BUILD.md).
2. Keep changes small, typed and offline-capable. Add English and German messages together. Use synthetic fixtures with redistribution rights.
3. Add regression tests and follow [the test guide](docs/TESTING.md). Include actual results, skipped checks and platform limitations in the pull request.
4. Update the feature matrix, changelog, dependency inventory and relevant decisions. Use [the version script](docs/RELEASING.md) for approved SemVer and Android code increases. Include package validation and documentation link checks.
5. Make atomic English Conventional Commits such as `fix(storage): reject newer schemas`. Review staged files for private data. Submit only work you can license under MIT or clearly document applicable third-party terms.

Follow the [code of conduct](CODE_OF_CONDUCT.md). Report vulnerabilities privately as described in [SECURITY.md](SECURITY.md).
