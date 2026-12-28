# CI/CD Workflows

Automated pipelines live in [`.github/workflows/ci-and-image.yml`](../../.github/workflows/ci-and-image.yml) as required by GitHub Actions.

- **`validate` job:** Runs on every push and pull request. Executes `tests/unit/test_repo_integrity.py` and dry-run verification of build/QEMU scripts.
- **`build-container` job:** Runs on Linux `x86_64` runners to build the Fedora Atomic `bootc` OCI container image.
- **Manual ISO build (`workflow_dispatch`):** Generates a bootable installer ISO with `bootc-image-builder` and emits `SHA256SUMS`.
- **Planned (Phase 7):** Keyless Sigstore/cosign signing, SPDX SBOM generation, automated headless QEMU boot + rollback verification.
