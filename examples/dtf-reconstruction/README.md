# Example: DTF Reconstruction

Goal: archive a committed overlay manifest and later attempt guarded reconstruction.

Expected behavior: re-authenticate all current members, validate policy and compatibility, reject stale/revoked identities, and create a new epoch/version when material differences exist.
