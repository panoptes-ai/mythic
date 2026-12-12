# Accepted decisions for #25

The workspace user explicitly accepted these decisions at `ad2821465d94cd31c8dca3b56280ba43f8b312d6` on 2026-12-11. [Acceptance record](conductor://workspace?id=a23428b7-5f34-4858-bf35-9425b4b7f58e&session=9a2aafe0-89d8-4139-b7ea-199308e76c54)

- Bind one exchange to one FMT-01 operation revision. This keeps replay and
  compensation inspectable without assigning a provider-specific job identity.
  Transport authentication and durable recovery remain open for RUN and SEC.
- Require positive guarantees before dispatch. Ordered omissions give callers a
  reproducible reason to revise the request. Automatic best-effort fallback
  would change the user's constraints. Capability vocabulary beyond the
  synthetic offline guarantee needs adapter feasibility evidence.
- Resolve adoption and delegation through the host's current authority state.
  Copying a grant into a request could preserve authority after revocation.
  SEC owns the enforcement and egress mechanisms.
- Keep completion unknown until the exchange supplies the expected revision.
  Disconnect and reconnection alone cannot resolve the outcome. Production
  evidence validation, cancellation confirmation and recovery require separate
  implementation evidence.
