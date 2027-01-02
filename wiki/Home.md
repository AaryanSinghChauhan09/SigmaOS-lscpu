# SigmaOS-lscpu

lscpu(1)-compatible CPU information reporter

**Status:** Implemented · stability `stable` · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `lscpu`, `sigmaos-lscpu`
- **Depends on:** none declared
- **Test evidence:** `cargo test: /proc/cpuinfo fixture parse; verified vs real lscpu output`
- **Next milestone:** Hardware and runtime integration

## Overview

lscpu(1)-compatible CPU information reporter.

Parses `/proc/cpuinfo` (x86 and ARM key variants) plus sysfs topology
(`/sys/devices/system/cpu`): architecture, op-modes, byte order,
thread/core/socket counts, model/family/stepping, MHz range, cache
hierarchy (L1d/L1i/L2/L3 with lscpu-style units), NUMA nodes, CPU
lists, virtualization (VT-x/AMD-V), and flag sets.

## Usage

```sh
lscpu [-p] [-c] [-a] [-b] [-e] [-y] [-h]
```

`-p` key="value" parseable output; `-c` includes the Flags line.

## Verification

Output compared against util-linux `lscpu` on an Alder Lake-P host —
matching architecture, topology (16 CPU / 12 cores / 2 threads),
model fields, MHz range, cache sizes (48K/32K/1280K/12M), NUMA, and
VT-x virtualization.

## License

GPL-3.0-or-later — see LICENSE.

## What's next

- Declared next milestone: Hardware and runtime integration
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector & registry
- [SigmaOS-meta](https://github.com/AaryanSinghChauhan09/SigmaOS-meta) — fleet status & agent guide
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers

## Links

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-lscpu)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
