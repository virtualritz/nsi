# Requirements Checklist

- [x] Every user-facing requirement has a matching contract row.
- [x] The non-functional requirements (additive API, cost, no
  recursion) are stated in the spec and covered by source evidence or
  the scale tests.
- [x] Every `Covered` row names a test or source file.
- [x] The two `Open` rows name what would close them.
- [x] Deterministic order is specified and tested.
- [x] Recursion is forbidden and a 2,000-node test proves it.
- [x] `None` means "the schema does not say" in every query.
- [x] Required attributes are distinguished from required connections.
- [x] Error payloads are owned and carry no panic path.
- [x] Object safety is stated and a `&dyn` test proves it.
- [x] The API is additive; the crate's minor version is 0.4.0.
