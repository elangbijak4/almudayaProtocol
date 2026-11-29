# Mail Service Feature Policy

- Default disabled.
- No public listener without explicit operator authorization.
- Require validated adapter and declared protocol compatibility.
- Keep credentials in a secret manager; never store secrets in this pack.
- Enforce rate limits, quotas, audit and rollback.
