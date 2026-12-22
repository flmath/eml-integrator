# EML Symbolic Integrator — Mathematical & Algorithmic Documentation

This directory contains the mathematical foundations and phase-by-phase software architecture for integrating elementary functions represented in Andrzej Odrzywołek's universal **EML** binary-tree calculus (*All elementary functions from a single binary operator*, arXiv:2603.21852, 2026):

$$
T ::= 1 \;\mid\; x \;\mid\; \operatorname{eml}(T, T), \qquad \operatorname{eml}(u, v) = \exp(u) - \ln(v).
$$

![EML Symbolic Integrator End-to-End 6-Phase Pipeline](../assets/pipeline-architecture.svg)

---

## Document Index

1. **[01-liouville-theorem-and-eml.md](01-liouville-theorem-and-eml.md)** — *Liouville's Theorem and Its Adaptation to the EML Operator*
   - Differential fields, elementary towers, and why EML collapses elementary expressions into exp-log binary trees.
   - Strong form of Liouville's Theorem ($f = D(v_0) + \sum c_i \frac{D(u_i)}{u_i}$) adapted to the uniform EML differentiation law $D(\operatorname{eml}(L, R)) = D(L)\exp(L) - D(R)/R$.
   - Conservation of exponential height and worked Liouville non-integrability proofs for shallow EML trees.

2. **[02-decidability-and-zero-equivalence.md](02-decidability-and-zero-equivalence.md)** — *Decidability: Can We Always Output `Integrable` vs. `Not Integrable` Without `Unknown`?*
   - Exact separation of malformed $\ln(0)$ trees (`DOMAIN_ERROR`, first appearing at $k=4$), piecewise branch-cut undecidability (**Richardson's Theorem, 1968**), and analytic differential-field decidability (**Risch's Theorem, 1969–1970**).
   - How **Risch's Structure Theorem** (and Ax's Differential Schanuel Theorem) reduces all $x$-dependent tower dependencies to **constant EML zero-equivalence**.
   - **Richardson–Macintyre–Wilkie parallel certification** under **Schanuel's Conjecture**: why running ball interval arithmetic alongside algebraic exp-log identity proving yields strictly binary (`INTEGRABLE` / `NOT_INTEGRABLE`) certified outputs on valid analytic germs.

3. **[03-eml-tree-simplification-and-decomposition.md](03-eml-tree-simplification-and-decomposition.md)** — *EML Binary Trees (Leaves $\lbrace 1, x \rbrace$): Simplification, Resultant Dissolution, and Exact-Cover Analysis*
   - The 7-rule bottom-up EML simplifier, including Universal Log Cancellation $\operatorname{eml}(A, \operatorname{eml}(\operatorname{eml}(A, B), 1)) \to \ln B$ and Multiplicative Dissolution $\exp(a - \ln b) \to e^a / b$.
   - Why independent branch integration fails when non-integrable residuals cancel ($\frac{1}{\ln x} - \frac{1}{(\ln x)^2} = D(x/\ln x)$), and how Quotient Dissolution $K = \mathcal{I}_{\text{elem}}(K) \oplus \mathcal{R}$ solves it via **Hermite Reduction**, the **Rothstein–Trager Resultant**, and **Risch Differential Equations (RDE)**.
   - Rigorous comparison of **Risch–Norman linear systems** vs. **Knuth's Dancing Links (DLX / Exact Cover)**, showing why derivative matching requires continuous field linear algebra while DLX excels at **minimum-gate EML AST tiling**.

4. **[04-eml-trees-up-to-depth-5.md](04-eml-trees-up-to-depth-5.md)** — *Catalog and Integrability Analysis of EML Trees Through Depth 5*
   - Exact verified combinatorial censuses by both tree height ($d = 0 \dots 5$) and `eml` gate count ($k = 0 \dots 5$).
   - **100% complete integrability tables** for all $38$ trees of depth $d \le 2$ ($18$ integrable, $20$ non-integrable) and all $78$ new unique functions of size $k = 3$ ($22$ integrable, $56$ non-integrable).
   - Milestone discoveries at Depth 4 and a **6-regime Structural Atlas of Depth 5** (emergence of $i\pi$ from pure `1` leaves, product $e^{-e}x e^x$, exact kernels $\frac{e^x}{x}$ for $\operatorname{Ei}(x)$ and $\frac{e}{\ln x}$ for $\operatorname{li}(x)$, and chain-rule integrable double exponentials $\exp(x - e^x)$ and $\exp(2x - e^x)$).

5. **[05-architecture-phases-and-algorithms.md](05-architecture-phases-and-algorithms.md)** — *Phase-by-Phase Architecture, Algorithms, Input/Output Reference, and Visual Diagrams*
   - Complete walkthrough of the Frontend and Phases 1–6 with architecture & algorithm SVG diagrams ([`pipeline-architecture.svg`](../assets/pipeline-architecture.svg), [`eml-tree-dissolution.svg`](../assets/eml-tree-dissolution.svg), [`risch-tower-quotient.svg`](../assets/risch-tower-quotient.svg), [`dlx-exact-cover-tiling.svg`](../assets/dlx-exact-cover-tiling.svg)).
   - Exact Rust module boundaries, data structures, input/output contracts, CLI examples across all three outcomes, and the **50 / 50 Charlwood benchmark** verification results.

6. **[06-classical-risch-vs-eml-innovations.md](06-classical-risch-vs-eml-innovations.md)** — *Classical Risch (SymPy & Mathematica) vs. New EML & Native Rust Architecture*
   - Side-by-side attribution matrix of classical computer-algebra algorithms (Risch Structure Theorem, Subresultant PRS, Hermite, Rothstein–Trager, Lazard–Rioboo, Risch–Norman, Euler/Chebyshev/Abel substitutions) vs. new contributions in `eml-integrator` ([`classical-risch-vs-eml.svg`](../assets/classical-risch-vs-eml.svg)).
   - Detailed analysis of strip-safe EML compilation, 7-rule EML dissolution, canonical quotient-space decomposition ($K = \mathcal{I}_{\text{elem}}(K) \oplus \mathcal{R}$) with Liouville proof certificates, D5 `ModCPoly` shifted biquadratic traces, Knuth DLX minimum-gate EML synthesis, native zero-dependency Rust performance/portability, and the structural advantages and trade-offs of EML.
