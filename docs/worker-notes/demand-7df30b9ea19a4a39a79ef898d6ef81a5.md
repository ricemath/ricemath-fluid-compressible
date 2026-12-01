I will add C ABI fixture replay and thread-isolation tests without changing fixtures or core code.
Replay will compare all 50 functions at both precisions against the Rust core, including error records.
I will check that a deliberate Fanno wrapper miswire is detected, restore it, and run the project gate.
Test counts, timings, and mutation-check results will be recorded here for the launcher commit.
