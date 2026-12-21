# Strigis Reader development rules

These rules apply throughout the repository and across all ten stages. The context, roadmap and development log live in docs/.

1. Read and follow AGENTS.md before modifying the project.
2. Read PROJECT_CONTEXT.md, ROADMAP.md and the development log.
3. Preserve existing user-authored files and designs.
4. Use modular, reusable and strongly typed code.
5. Separate UI, business logic, persistence and platform-specific functionality.
6. Avoid unnecessary dependencies and duplicated implementations.
7. Use English source documentation, Git commit messages and release documentation.
8. Keep the application translatable.
9. Never hardcode credentials, tokens or local user-specific paths.
10. Maintain lockfiles and reproducible builds.
11. Implement automated tests for new functionality.
12. Run relevant linting, formatting, type checks, tests and builds.
13. Never claim a test or build succeeded unless it actually ran successfully.
14. Keep the feature matrix and changelog updated.
15. Document technical debt, unsupported features and known issues.
16. Implement structured, privacy-preserving debugging and logging.
17. Do not leave fake functionality, silent failures or misleading placeholders.
18. Respect dependency licenses and copyright notices.
19. Maintain Git history using clear, atomic Conventional Commits.
20. Never use destructive Git commands or force-push.
21. Never commit signing keys, credentials, user books or private debugging data.
22. Stop after the requested development stage. Do not automatically execute future stages.
23. Produce a functional, testable intermediate build whenever the required toolchain is available.
24. Update docs/DEVELOPMENT_LOG.md and a stage completion report after each stage.

See [BUILD.md](docs/BUILD.md) and [TESTING.md](docs/TESTING.md) for verification. Keep the product original, offline-first and DRM-free. Never upload original book files through progress synchronization. No push, tags or publication without authorization and successful verification.
