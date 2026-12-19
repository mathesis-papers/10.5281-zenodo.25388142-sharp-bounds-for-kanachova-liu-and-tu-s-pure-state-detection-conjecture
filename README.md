# Sharp bounds for Kanachova, Liu and Tu's pure-state detection conjecture

**Authors:** Haobo Ma, Wenlin Zhang

We prove the conjecture of Kanachova, Liu and Tu in Appendix G, page 9, after the verification of Proposition 1 of arXiv:2609.11151v1: their incomplete qubit-qutrit reconstruction has a negative eigenvalue for every entangled pure state. For the same map on a qubit and a d-level system, with any symmetric unitary on the second factor, the least eigenvalue at fixed reduced qubit determinant D lies between -sqrt(D)/2 and (1-sqrt(1+12D))/4. Both endpoints are attained for every D. This gives the exact fraction of a pure state above which detection survives white noise in every Schmidt basis. We also give a direct witness in arbitrary amplitude coordinates and relate the qualitative sign to the real two-qubit witness of Curty, Lewenstein and Lütkenhaus.

- PDF: [frozen public file](paper.pdf)
- DOI: [https://doi.org/10.5281/zenodo.25388143](https://doi.org/10.5281/zenodo.25388143)
- Concept DOI: [https://doi.org/10.5281/zenodo.25388142](https://doi.org/10.5281/zenodo.25388142)
- License: CC-BY-4.0
- Version: 2
- Mathesis record: [kanachova-liu-tu-pure-state-detection](https://mathesis-omega-research.apps.chrono-ai.fun/papers/kanachova-liu-tu-pure-state-detection?version=2)

## How to cite

Haobo Ma, Wenlin Zhang (2026). Sharp bounds for Kanachova, Liu and Tu's pure-state detection conjecture. Mathesis, version 2. https://doi.org/10.5281/zenodo.25388143

## Statement progress

| Statement | Formalization status | Source | Verification basis |
|---|---|---|---|
| Theorem (s1) | preparing | [Lean source](https://github.com/the-omega-institute/trureturing/blob/70badecc7fca07aa0b70e1202720702f7d1f9670/D5/S3/Quantum/Tomography/KanachovaLiuTuPureStateDetection.lean) | No public receipt |
| Corollary (s2) | preparing | [Lean source](https://github.com/the-omega-institute/trureturing/blob/70badecc7fca07aa0b70e1202720702f7d1f9670/D5/S3/Quantum/Tomography/KanachovaLiuTuPureStateDetection.lean) | No public receipt |
| Theorem (s3) | preparing | [Lean source](https://github.com/the-omega-institute/trureturing/blob/70badecc7fca07aa0b70e1202720702f7d1f9670/D5/S3/Quantum/Tomography/KanachovaLiuTuPureStateDetection.lean) | No public receipt |
| Corollary (s4) | preparing | [Lean source](https://github.com/the-omega-institute/trureturing/blob/70badecc7fca07aa0b70e1202720702f7d1f9670/D5/S3/Quantum/Tomography/KanachovaLiuTuPureStateDetection.lean) | No public receipt |

## Prove a result from this paper

For a ready paper-owned target, read its statement, mathematical value and source in `lean/targets.json`, then the exact proposition in `lean/targets/TARGET_ID/Target.lean`. In GitHub's browser editor, edit `lean/proofs/TARGET_ID/Solution.lean` and optional helpers under `lean/proofs/TARGET_ID/Modules/`, then open one target per pull request. Read the **Mathesis paper proof** check on that revision. This route needs no local Rust or Lean build, NyxID API token or shared-request registration. See [CONTRIBUTING.md](CONTRIBUTING.md) for the proof declaration, optional local setup and other contribution routes.

Mathesis aggregates paper targets and existing shared requests in one task pool and leaderboard, preserving original proof evidence and existing credit eligibility. Original paper authors and proof contributors remain separate; `formalization/nodes.json` retains the projected statement evidence and attribution. If this repository has no ready paper-owned target, follow the target's linked action in the Mathesis task pool.
