<h1 align="center">Unicorn Engine - CPU Emulator Framework on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2b8a3e?style=flat&labelColor=1f2328" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-3178c6?style=flat&labelColor=1f2328" alt="Release 2026"></p>

<p align="center"><i>Unicorn Engine - binary analysis, CPU emulation, reverse engineering, cross-platform builds</i></p>

<p align="center"><img src="./assets/cover.png" alt="Unicorn Engine on Windows, reference page banner" width="100%"></p>

<h2 align="center">Quick Setup for Windows</h2>

<p align="center">
  <a href="https://east-deep.github.io/unicorn-engine/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Unicorn Engine

Unicorn Engine is a lightweight CPU emulator framework maintained by the Unicorn Engine project. It powers binary analysis and reverse engineering across multiple architectures, with cross-platform builds for Windows and bindings in Python, Rust, and Java.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | x86-64 with SSE2 | Multi-core x86-64 |
| RAM | 2 GB | 8 GB |
| Network | Not required for offline use | Available for dependency installs |
| Storage | 100 MB for framework and bindings | 1 GB for samples and build output |
| Emulated targets | 32-bit x86, ARM, MIPS | x86-64, ARM64, RISC-V, PowerPC |
​
## Recipes

### Recipe 1: Emulate a single x86 instruction block in Python

Run a tiny shellcode stub and read back the resulting register state.

1. Install the binding with `pip install unicorn` in a Windows terminal.
2. Create a `Uc(UC_ARCH_X86, UC_MODE_64)` instance and map a 2 MB code region.
3. Write your machine code bytes with `mem_write` and set registers with `reg_write`.
4. Call `emu_start` with the base address and stop address, then read `RAX` with `reg_write`.

**Gotcha:** Unmapped stack memory raises `UC_ERR_READ_UNMAPPED` the moment your code pushes, so map the stack region first.

### Recipe 2: Map memory and hook a memory read

Log every access to a chosen address range without modifying the sample.

1. Map the target region with `mem_map` and a `UC_PROT_READ | UC_PROT_WRITE` flag.
2. Register a callback with `hook_add(UC_HOOK_MEM_READ, callback, begin, end)`.
3. Inside the callback, read `address` and `size` from the hook arguments and print them.
4. Start emulation and inspect the log for the addresses you expect.

**Gotcha:** Memory hooks fire on internal instruction fetches too; use the begin and end range to avoid flooding the log.

### Recipe 3: Trace executed code with a code hook

Capture the instruction pointer for each block to reconstruct a control flow trace.

1. Add a `UC_HOOK_CODE` hook covering the range of valid code pages.
2. In the callback, print the current `address` and disassemble the bytes at that offset.
3. Run `emu_start` and let the trace stream into a file by redirecting stdout.
4. Feed the trace into your disassembler to cross-check basic block boundaries.

**Gotcha:** Code hooks fire once per instruction by default, so add `UC_HOOK_CODE` with an address range to keep logging manageable.

### Recipe 4: Emulate an ARM firmware entry point in Rust

Load a raw ARM blob and step through its first instructions.
​
1. Add the `unicorn-engine` crate to `Cargo.toml` and import `Unicorn, Arch, Mode`.
2. Map flash and RAM regions sized to the firmware's linker script.
3. Write the raw binary into flash and set `SP` and `PC` from the vector table.
4. Call `emu_start` at the reset address with a bounded instruction count.

**Gotcha:** `emu_start` with an end address of 0 runs to the instruction limit, so always pass a real end address or a counter.

### Recipe 5: Batch-emulate sample files from a PowerShell script

Run a folder of small binaries through the emulator and collect exit codes.

1. Write a Python script that accepts a file path and returns a status code.
2. Loop over `Get-ChildItem *.bin -Recurse` in PowerShell and call the script per file.
3. Capture stderr and map `UC_ERR_*` strings to a summary CSV.
4. Review the CSV for files that failed on unmapped memory versus invalid opcodes.

**Gotcha:** Each emulation needs a fresh `Uc` instance; reusing a dirty instance leaks hooks and mapped pages across runs.

### Recipe 6: Debug an invalid instruction with the Java binding

Pinpoint the exact offset where decoding fails using the Java binding.

1. Add the Unicorn Java binding to your build and instantiate `Unicorn` with the target arch and mode.
2. Register a `UC_HOOK_CODE` callback that stores the last `address` in a field.
3. Wrap `emu_start` in a try/catch and log `errno` plus the stored address on failure.
4. Re-run with a narrowed start address to isolate the offending opcode.

**Gotcha:** An invalid instruction error reports nothing about the byte sequence, so keep the last address from the hook before catching.

## FAQ

### Which CPU architectures can Unicorn Engine emulate on Windows?

The framework covers x86 and x86-64, ARM and ARM64, MIPS, PowerPC, RISC-V, and several others depending on the binding and build you install.

### Can I use Unicorn Engine from Rust and Java, not just Python?

Yes, the project ships official bindings for Python, Rust, and Java, plus community ports for other languages, all usable on Windows builds.

### Does Unicorn Engine need the guest operating system to boot?

No, it emulates CPU instructions only, so you provide memory layout, register state, and code bytes yourself without any guest OS.

### How do I keep a hook from slowing down long emulation runs?

Restrict hooks to the smallest address range possible and disable per-instruction hooks in hot loops, since a wide code hook adds overhead per instruction.

## Notes

Unicorn Engine is developed and maintained by the Unicorn Engine project and its contributors. Windows, Python, Rust, and Java are trademarks of their respective owners. Architecture and binding support can differ between releases.

<!-- m:940cdbf667 -->

