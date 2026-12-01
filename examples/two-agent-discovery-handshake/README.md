# Example: Two-Agent Discovery and Handshake

Goal: two authorized agents on one LAN discover each other, authenticate, establish a secure channel, transfer a test payload and close cleanly.

Preconditions: isolated/authorized LAN, trust roots provisioned, discovery interface configured, secure transport adapter reviewed.

Expected evidence: beacon logs without secrets, peer state transitions, handshake transcript identifiers, READY barrier, payload integrity result and CLOSE_ACK.

Negative tests: forged beacon, expired identity, incompatible version and timeout.
