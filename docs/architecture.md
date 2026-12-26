# UI architecture

Hertz frontend -> typed UI representation -> backend-neutral component tree -> layout/state/event semantics -> platform renderer adapter.

The core crate owns portable semantics only. Web, Android, iOS and desktop renderers must be separate adapters; platform SDKs and event loops must not leak into this crate. Invariants: deterministic tree, stable keys, accessibility preservation, platform-independent layout tests, and compiler UI IR ratification before promising `.hz` UI syntax.
