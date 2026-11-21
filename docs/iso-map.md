# ISO / standard map

Every protocol claim this package makes is anchored to a standard read through the `primarysource`
MCP tools, never stated from memory (a `D:\code\AGENTS.md` rule). This file is the index: which
clause backs which module, and which claims have **no** primary source loaded and are therefore
marked unverified in the code.

## Confirmed against a loaded source

| Claim | Module | Standard | Where |
|---|---|---|---|
| ReadDTCInformation service id = `0x19` (mnemonic RDTCI) | `model.READ_DTC_INFORMATION` | ISO 14229-1:2013 | §11.3 ReadDTCInformation (0x19) Service — `iso:14229-1@2013§11.3`; request SID `0x19` in the message-definition tables (e.g. Table 257) |
| ClearDiagnosticInformation service id = `0x14` (mnemonic CDTCI) | `model.CLEAR_DIAGNOSTIC_INFORMATION` | ISO 14229-1:2013 | §11.2 ClearDiagnosticInformation; request SID `0x14` in Table 250 and the §11.2.5 message-flow example |

The DTC display form (letter + four hex digits) and its P/C/B/U categorisation are the OBD-II DTC
naming convention; the letters label powertrain / chassis / body / network. `17OBDG01` uses the same
display codes for its fault codes, which is what lets the app table and the GM document join at the
DTC layer.

## Not in `primarysource` — marked unverified in code

| Claim | Module | Would-be source | Status |
|---|---|---|---|
| Two-byte DTC packing: top-2 bits of byte 0 → P/C/B/U; nibbles → the four digits | `model.encode` / `model.decode` | SAE J2012 / ISO 15031-6 | **Unverified.** Implements the conventional format; the module docstring and `encode`/`decode` say so. Neither J2012 nor ISO 15031-6 is loaded (`iso_docs` lists 15031-3 only). The `encode`↔`decode` round-trip is tested, but the mapping to the on-wire bytes is not confirmed against the normative source. |

If SAE J2012 or ISO 15031-6 is later fetched into `primarysource`, read it and replace this
"unverified" note with a clause citation, and lift `gd.format.verified` in `ROADMAP.md`.
