# protoc-gen-validate

`validate/validate.proto` from
[bufbuild/protoc-gen-validate](https://github.com/bufbuild/protoc-gen-validate)
(Apache-2.0), copied unmodified from tag `v1.2.1`
(commit `7b06248484ceeaa947e93ca2747eccf336a88ecc`), the version the
devcontainer pins as `PROTO_GEN_VALIDATE_VERSION`.

`proto/register/register.proto` imports it for its validation rules. The Rust
build compiles against this copy so that it needs no network access. prost
ignores the rules themselves.

Keep it in step with `PROTO_GEN_VALIDATE_VERSION` in `.devcontainer/Dockerfile`.
