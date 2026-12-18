# protovalidate

`buf/validate/validate.proto` from
[bufbuild/protovalidate](https://github.com/bufbuild/protovalidate)
(Apache-2.0), copied unmodified from tag `v1.2.2`
(commit `4baed765070e580226a0a30bf2a357cc027dc1f7`,
path `proto/protovalidate/buf/validate/validate.proto`).

The EVE API protos import it to declare validation rules (see
`proto/register/register.proto`). It is kept in the repository so that every
code generator and the Rust crate build against the same pinned copy without
downloading it.

To update, replace the file with the one from a newer tag, update the tag and
commit above, change the matching `buf.build/bufbuild/protovalidate:<tag>`
dependency in `proto/buf.yaml`, and run `buf dep update` in `proto/`.
