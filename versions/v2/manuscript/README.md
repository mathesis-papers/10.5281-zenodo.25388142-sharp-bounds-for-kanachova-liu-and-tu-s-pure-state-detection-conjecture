# Sharp bounds for Kanachova, Liu and Tu's pure-state detection conjecture

Haobo Ma and Wenlin Zhang, 17 December 2026. CC BY 4.0.

Build with Tectonic 0.17.0 using `tectonic note.tex`. Alternatively, run
`pdflatex -no-shell-escape -halt-on-error note.tex` twice with the packages
in the preamble installed. The bibliography is included in `note.tex`.

Theorem 1 gives the amplitude witness, and Corollary 2 gives the consequence
for the 23 measured parameters. Theorem 3 proves the sharp spectral bounds
and Corollary 4 gives the exact white-noise threshold. These are written
proofs. The Lean declaration linked in the note proves existence of a
negative real eigenvalue and a nonzero eigenvector for every normalized
non-product complex qubit–qutrit vector for the stated reconstruction.

The algebraic checker uses integer polynomial coefficients in the twelve
independent real amplitude coordinates. It checks expectation, orthogonality,
normalization, the Lagrange identity, and Hermiticity.

```sh
rustc --edition=2021 -C overflow-checks=yes -O verify.rs -o verify
./verify > verification.txt
```

The expected SHA-256 of `verification.txt` is
`67e5729a7e5011d3adc8fe7c7e0e9a973b08832a5924c215e55a9d5076880459`.
