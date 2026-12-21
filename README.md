# Error Control Coding: Fundamentals and Applications

Independent study notes for Shu Lin and Daniel J. Costello Jr. Start with the [chapter index](CHAPTERS.md) or [runnable examples](examples.md).

## Edition scope

This guide follows the printed Pearson Education International second edition, a labeled alternative to the 1983 first edition whose complete section sequence could not be verified. There are 22 chapters, 170 numbered sections and three appendices. Pearson lists U.S. second-edition ISBN 9780130426727 (released 2004, ©2005); its abbreviated web outline has 21 chapter entries. For sequence and terminology, use the [print evidence](REFERENCES.md).

## How to study

Write down which errors a receiver can observe, whether faults cluster, and what happens when a word cannot be corrected. Then choose among extra redundancy, more receiver work, and retransmission. Compare detected-but-lost data separately from data delivered with undetected errors. Scope is accidental corruption in storage and communication links.

## SECDED lab

An extended Hamming (8,4) code protects a four-bit stored value. Under the lab's at-most-two-flips assumption, the receiver returns the original payload for zero or one flipped bit and returns no payload for a detected pair. Codebook enumeration checks the compact decoder independently.

![Handling one and two storage faults](diagrams/secded.svg)

[Commands and test model](examples/README.md).

## Local reader

Run `python3 -m http.server 8000` from the repository root and open `http://localhost:8000`. The reader fetches Markdown over HTTP and uses JavaScript rendering; the Markdown is also readable directly.

Independent notes and examples. See [LICENSE](LICENSE).
