<img src="assets/icon.svg" width="64" height="64" alt="EML Integrator">

# EML Integrator

Symbolic elementary integrator built in **Rust** (zero external crate dependencies) around Andrzej Odrzywołek's universal binary operator (*All elementary functions from a single binary operator*, arXiv:2603.21852, 2026):

$$
\operatorname{eml}(x, y) = \exp(x) - \ln(y), \qquad T ::= 1 \;\mid\; x \;\mid\; \operatorname{eml}(T, T).
$$

![EML Symbolic Integrator End-to-End 6-Phase Pipeline](assets/pipeline-architecture.svg)

---

## Pipeline Summary

See **[doc/05-architecture-phases-and-algorithms.md](doc/05-architecture-phases-and-algorithms.md)** for the full phase-by-phase walkthrough, visual diagrams, and input/output specifications:

1. **Multi-Dialect Frontend ([src/parser.rs](src/parser.rs), [src/ast.rs](src/ast.rs), [src/num.rs](src/num.rs)):** Parses **Mathematica** (`InputForm` & `FullForm`, implicit multiplication, `Exp[x]`, `Log[x]`, `Sin[x]^2`), **SymPy** (`exp(x)`, `log(x)`, `Rational(p, q)`, `**`), and **raw EML trees** (`eml(L, R)`) over arbitrary-precision `BigInt`, `BigRat`, and `GaussRat` ($\mathbb{Q}(i)$).
2. **Phase 1 — Singularity-Free Hash-Consed EML Compiler ([src/eml.rs](src/eml.rs)):** Compiles valid elementary functions into deduplicated `{1, x, eml}` DAGs with bounded half-angle `ArcTan` lowering and $e^2$-scaled complex strips so real domains never hit synthetic $\ln(0)$ singularities or $2\pi i$ branch wraps.
3. **Phase 2 — 7-Rule Bottom-Up EML Simplifier & Ball Oracle ([src/simplify.rs](src/simplify.rs)):** Executes Universal Log Cancellation $\operatorname{eml}(A, \operatorname{eml}(\operatorname{eml}(A, B), 1)) \to \ln B$, Multiplicative Dissolution $\exp(a - \ln b) \to e^a / b$, Euler principal-branch reductions, and `ComplexBall` interval zero-testing, trapping genuine $\ln(0)$ `DOMAIN_ERROR` inputs.
4. **Phase 3 — Algebraic Rationalizer & Risch Tower Builder ([src/algebraic.rs](src/algebraic.rs), [src/poly.rs](src/poly.rs), [src/risch.rs](src/risch.rs)):** Rationalizes trigonometric-radical, Euler-quadratic, shifted linear radical, binomial radical, palindromic quartic, order-3 pseudo-elliptic biquadratic torsion, and integration-by-parts forms, then lifts into an algebraically independent differential tower $K_n = C(x)(\theta_1, \dots, \theta_n)$ via **Risch's Structure Theorem** and Collins–Brown subresultant GCDs.
5. **Phase 4 — Recursive Quotient Dissolution ([src/risch.rs](src/risch.rs)):** Projects $f \in K_n$ onto $K_n = \mathcal{I}_{\text{elem}}(K_n) \oplus \mathcal{R}$ via **Hermite Reduction**, **Rothstein–Trager Resultants** (over $\mathbb{Q}(i)$, Galois-invariant quadratics, and Tschirnhaus-shifted D5 biquadratics), logarithmic integration by parts (Bronstein Theorem 5.2.1), and **Risch–Norman RDE quotient projection**, decomposing non-integrable inputs into maximal `integrable_part` + `irreducible_kernel` + `Liouville proof certificate`.
6. **Phases 5 & 6 — Elementary Back-Simplifier, Knuth DLX Tiler & Derivative Verifier ([src/elementary.rs](src/elementary.rs), [src/dlx.rs](src/dlx.rs), [src/lib.rs](src/lib.rs)):** Reconstructs real `Sin`, `Cos`, Lazard–Rioboo `ArcTan`, `ArcSin`, and `Sqrt` alongside a minimum-gate `{1, x, eml}` DAG synthesized via **Knuth's Dancing Links (DLX)** exact cover, verified numerically across real and complex sample points.

---

## Quick Start

```bash
# Integrate Mathematica InputForm (elementary output + minimal DLX EML tree)
cargo run --release -- "x Exp[x]" --format mathematica
cargo run --release -- "Sin[x]^2" --format mathematica
cargo run --release -- "Cos[x]^2/Sqrt[Cos[x]^4 + Cos[x]^2 + 1]" --format mathematica

# Integrate SymPy expressions (including cancelling non-integrable residuals)
cargo run --release -- "1/log(x) - 1/log(x)**2" --format sympy
cargo run --release -- "exp(exp(x)) + x*exp(x)*exp(exp(x))" --format sympy

# Dissolve non-integrable expressions into integrable part + irreducible kernel + Liouville proof
cargo run --release -- "(2 - 2*x**2)*exp(-x**2)" --format sympy
cargo run --release -- "eml(eml(x, 1), x)" --format eml

# JSON output, EML compilation, or 7-rule EML simplification
cargo run --release -- "1 / (x^2 + 1)" --format mathematica --json
cargo run --release -- to-eml "x * exp(x)"
cargo run --release -- simplify "eml(eml(1, x), 1)" --format eml

# Run full test suite (all 50/50 Charlwood benchmark problems + exhaustive EML censuses)
cargo test --release
```

---

## Documentation

See **[doc/README.md](doc/README.md)** for the complete documentation index:

1. **[01-liouville-theorem-and-eml.md](doc/01-liouville-theorem-and-eml.md)** — Liouville's Theorem adapted to the EML operator
2. **[02-decidability-and-zero-equivalence.md](doc/02-decidability-and-zero-equivalence.md)** — Decidability, Richardson's Theorem, Risch's Structure Theorem, and Schanuel's Conjecture
3. **[03-eml-tree-simplification-and-decomposition.md](doc/03-eml-tree-simplification-and-decomposition.md)** — 7-rule EML simplification, resultant quotient dissolution, and Dancing Links (DLX) analysis
4. **[04-eml-trees-up-to-depth-5.md](doc/04-eml-trees-up-to-depth-5.md)** — Complete census and integrability analysis of EML trees through Depth 5
5. **[05-architecture-phases-and-algorithms.md](doc/05-architecture-phases-and-algorithms.md)** — Phase-by-phase pipeline architecture, algorithms, input/output contracts, and visual diagrams
6. **[06-classical-risch-vs-eml-innovations.md](doc/06-classical-risch-vs-eml-innovations.md)** — Classical Risch (SymPy & Mathematica) vs. new EML, Quotient Dissolution, DLX, and Native Rust advantages
