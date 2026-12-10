# Repository Workflow

[日本語](repository.ja.md)

## Language Policy

English is the repository's primary language. Keep `README.md`, ordinary Markdown under `docs/`, `CONTRIBUTING.md`, and `SECURITY.md` paired with Japanese `.ja.md` versions. Link each pair in both directions and update both files in the same change. Preserve requirements, decisions, constraints, and implementation status across languages. Link to the matching language when available and share language-independent files.

Use English for `AGENTS.md`, `CHANGELOG.md`, issue and PR templates, commit messages, and source comments. AI agents report their work to the owner in Japanese.

## Owner and External Contributors

- **Owner (ReaQwQ):** Commit directly to `main` and use ordinary fast-forward pushes. Issues, working branches, and PRs are optional. The same workflow applies to agents acting on the owner's request.
- **External contributors:** Open a PR against `main` from a fork or a working branch you can write to. GitHub requires a PR, passing CI, and owner approval through [CODEOWNERS](../.github/CODEOWNERS). The owner is the sole exception to the direct-push restriction on `main`.
- If you use a working branch, start from current `main` and use `<type>/<issue-number>-<short-English-description>`. Omit the number for work without an issue. Examples are `fix/42-handle-timeout` and `docs/update-setup`.

## Owner Delivery Checklist

1. Make the requested changes and review the diff.
2. Run [local verification](development.md#verification) and any checks specific to the change. Review the staged diff and commit with Conventional Commits.
3. Confirm the remote branch is the expected fast-forward base. An owner request normally includes a standard push to `origin` without a separate push instruction.
4. Check the GitHub Actions result for the pushed commit and report it.

Hold the push and report the blocker if the change may expose sensitive information, lacks permission for public distribution, fails validation, or conflicts with remote changes. Follow any explicit instruction to keep work local. History rewrites, force pushes, tag creation, and release publication require separate explicit instructions.

## Commits

Use [Conventional Commits 1.0.0](https://www.conventionalcommits.org/en/v1.0.0/). Write English subjects in the form `<type>(<scope>): <description>`, for example `fix(config): preserve unknown settings`. Choose a type that describes the change, such as `feat`, `fix`, `docs`, `refactor`, `test`, `build`, `ci`, or `chore`. For incompatible changes, add an English `BREAKING CHANGE:` footer with the impact and migration steps.

Keep one logical change per commit and describe the change itself concisely. Leave phase numbers, work stages, and instructions to an AI out of the subject. Review `git diff --cached` and local check results before committing. Include lockfile and configuration changes in that review. Record changes affecting users or developers under `Unreleased` in [CHANGELOG.md](../CHANGELOG.md).

## Pull Requests, Review, and Merge

1. Give the PR an English title in the commit format. When there is a related issue, use `Closes #42` or `Refs #42` in the body.
2. Use the template to explain the change, verification results, and compatibility impact. Review intended behavior, regressions, tests, dependencies, and compatibility.
3. The owner squash-merges external PRs after `Verify (Windows x64)` passes, owner approval is recorded, and review threads are resolved. Keep the squash subject in the commit format, preserve any required footers, and delete the working branch after merge.

## History Protection

Preserve published history in normal development. A separate GitHub ruleset blocks force pushes and deletion on `main` for everyone, including the owner. For any explicitly authorized maintenance exception, create a restorable local backup, verify the final tree is unchanged, present the proposed history, and get the owner's final approval before updating the remote. Pin the confirmed remote SHA in `--force-with-lease` and restore normal protection immediately afterward. Ordinary development does not use this exception.

## Dependencies and CI

Dependabot checks Cargo and GitHub Actions weekly. Review its PRs like manual changes, including compatibility, the lockfile or Action reference, and CI. Workflow tokens are read-only and external Actions are pinned to full commit SHAs.

Use Dependabot alerts to review vulnerabilities when enabled. Consider periodic scans once the risks to monitor and the notification channel are defined. See [SECURITY.md](../SECURITY.md) for private reporting.
