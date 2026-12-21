# Storage word SECDED

```sh
python3 examples/secded.py
rustc --edition=2021 -D warnings examples/secded.rs -o /tmp/lin-secded
/tmp/lin-secded
```

All 16 payloads are checked under zero, one and two bit flips. A full scan of the 16 codewords independently checks nearest distance. A double flip has no codeword within distance one, so the decoder reports a double error and returns no data. Do not rely on that status outside the model; three flips can be miscorrected.

The run checks 592 cases: 16 clean, 128 single and 448 double. The zero payload with flip mask `0x03` reports `double no_data`.
