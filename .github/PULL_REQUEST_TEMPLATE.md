## Summary

<!-- Describe what this PR changes and why. -->

## Related issue

<!-- e.g. Closes #123 -->

## Type of change

- [ ] Bug fix
- [ ] New feature
- [ ] Breaking change
- [ ] Documentation
- [ ] Refactor / maintenance

## Verification

All checks below must pass before this PR can be merged. The same gates run in the
`Test` workflow on every pull request.

- [ ] `cargo fmt --all -- --check`
- [ ] `cargo clippy --all-targets --all-features -- -D warnings`
- [ ] `cargo test --all-targets`
- [ ] `cargo test --all-targets --no-default-features`
- [ ] `cargo test --all-targets --all-features`
- [ ] `python -m zensical build --clean`

## Checklist

- [ ] I ran the commands above locally and they all pass.
- [ ] I added or updated tests covering the behavior changed.
- [ ] I updated documentation where needed (README, `docs/`, or examples).
- [ ] My commit messages follow the conventional-commit subject style.
- [ ] No generated output (`site/`, `.cache/`, `target/`) is included in this PR.
