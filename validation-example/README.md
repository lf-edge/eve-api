# Protobuf Validation Example

This example shows how to check messages against the validation rules declared
in the `.proto` files with [protovalidate](https://github.com/bufbuild/protovalidate).
The rules live in the message descriptors, so no extra code is generated; the
same check works on the client and on the server.

## How to validate messages

```go
import (
    "buf.build/go/protovalidate"
    "github.com/lf-edge/eve-api/go/register"
)

msg := &register.ZRegisterMsg{
    PemCert: []byte("certificate data"),
    Serial:  "DEVICE-123",
    // ...
}

// Returns nil, or a *protovalidate.ValidationError listing every violation.
if err := protovalidate.Validate(msg); err != nil {
    fmt.Printf("Validation failed: %v\n", err)
}
```

Run the example with `go run .` in this directory.
