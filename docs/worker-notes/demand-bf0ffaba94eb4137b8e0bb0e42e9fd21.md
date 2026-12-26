start: resolve CHANGELOG.md conflict, then check csharp/ Measured overloads state
resolved CHANGELOG conflict (kept both). C# has only X28 uncertain; checking generator to extend to uncertain_calls.h
generated csharp/src/{Native.Uncertain,Compressible.UncertainCalls}.cs via tools/capi/gen_csharp_uncertain.py (50 fns); next: build, test, README, guide
csharp builds; building capi lib to run tests
