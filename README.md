<img src="assets/icon.svg" width="64" height="64" alt="">

# EML Integrator

Symbolic elementary integrator built in **Rust** (zero external crate dependencies) around Andrzej Odrzywołek's universal binary operator (*All elementary functions from a single binary operator*, arXiv:2603.21852, 2026):

$$\operatorname{eml}(x, y) = \exp(x) - \ln(y), \qquad T ::= 1 \;\mid\; x \;\mid\; \operatorname{eml}(T, T).$$

## Features

- **Multi-Dialect Frontend ([src/parser.rs](src/parser.rs)):** Accepts **Mathematica** (`InputForm` & `FullForm`, implicit multiplication, `Exp[x]`, `Log[x]`, `Sin[x]^2`), **SymPy** (`exp(x)`, `log(x)`, `Rational(p, q)`, `**`), and **raw EML trees** (`eml(L, R)`).
- **Singularity-Free Hash-Consed EML DAG Compiler ([src/eml.rs](src/eml.rs)):** Compiles valid elementary functions into deduplicated `{1, x, eml}` DAGs without injecting synthetic $\ln(0)$ singularities.
- **7-Rule Bottom-Up EML Simplifier & Ball Constant Oracle ([src/simplify.rs](src/simplify.rs), [src/num.rs](src/num.rs)):** Executes Universal Log Cancellation $\operatorname{eml}(A, \operatorname{eml}(\operatorname{eml}(A, B), 1)) \to \ln B$, Multiplicative Dissolution $\exp(a - \ln b) \to e^a / b$, Euler principal-branch reductions, and complex ball zero-testing.
- **Regular Differential Tower & Quotient Dissolution ([src/poly.rs](src/poly.rs), [src/risch.rs](src/risch.rs)):**
  - Builds algebraically independent towers $K = C(x)(\theta_1, \dots, \theta_n)$ via **Risch's Structure Theorem**.
  - Dissolves $f \in K$ into **`integrable_part` + `irreducible_kernel` + `Liouville proof certificate`** via **Hermite Reduction**, **Rothstein–Trager Resultants** (with Bronstein's differential-GCD constant root separation, Galois-invariant quadratic extensions, and quotient-field shifted biquadratic extensions), logarithmic integration-by-parts reduction, and **Risch–Norman RDE quotient projection**.
- **Algebraic & Pseudo-Elliptic Rationalization ([src/algebraic.rs](src/algebraic.rs)):** Rationalizes trigonometric-radical, Euler-quadratic, shifted linear radical, binomial radical, palindromic quartic, order-3 pseudo-elliptic biquadratic torsion, and inverse-trig/logarithmic integration-by-parts forms into exp-log towers.
- **Elementary Function Back-Simplification ([src/elementary.rs](src/elementary.rs)):** Reconstructs standard real elementary functions (`Sin`, `Cos`, `ArcTan` via Lazard–Rioboo conjugate-log pairing, `ArcSin`, `Sqrt`) from complex exponential-logarithmic antiderivatives alongside minimal **Dancing Links (DLX)** EML trees ([src/dlx.rs](src/dlx.rs)).
- **Benchmark Suites ([tests/charlwood_problems.rs](tests/charlwood_problems.rs), [tests/integration_suite.rs](tests/integration_suite.rs)):** Solves and derivative-verifies **50/50 (100%)** of Kevin Charlwood's 2008 symbolic integration benchmark problems as well as exhaustive EML tree censuses ($d \le 2$, $k=3$, $k=4$, and the Depth-5 Atlas).

## Quick Start

```bash
# Integrate Mathematica InputForm
cargo run -- "x Exp[x]" --format mathematica
cargo run -- "Sin[x]^2" --format mathematica

# Integrate SymPy expressions (including cancelling non-integrable residuals)
cargo run -- "1/log(x) - 1/log(x)**2" --format sympy
cargo run -- "exp(exp(x)) + x*exp(x)*exp(exp(x))" --format sympy

# Dissolve non-integrable expressions into integrable part + irreducible kernel + Liouville proof
cargo run -- "(2 - 2*x**2)*exp(-x**2)" --format sympy
cargo run -- "eml(eml(x, 1), x)" --format eml

# JSON output, EML compilation, or 7-rule EML simplification
cargo run -- "1 / (Exp[x] + 1)" --json
cargo run -- to-eml "x * exp(x)"
cargo run -- simplify "eml(eml(1, x), 1)" --format eml

# Run full test suite (all 38 depth<=2 trees, all 80 k=3 trees, k=4 singularities, Depth-5 Atlas, SymPy & Mathematica)
cargo test
```

## Mathematical Documentation

See **[doc/README.md](doc/README.md)** for the mathematical foundations:
1. [01-liouville-theorem-and-eml.md](doc/01-liouville-theorem-and-eml.md) — Liouville's Theorem adapted to the EML operator
2. [02-decidability-and-zero-equivalence.md](doc/02-decidability-and-zero-equivalence.md) — Decidability, Richardson's Theorem, Risch's Structure Theorem, and Schanuel's Conjecture
3. [03-eml-tree-simplification-and-decomposition.md](doc/03-eml-tree-simplification-and-decomposition.md) — 7-rule EML simplification, resultant quotient dissolution, and Dancing Links (DLX) analysis
4. [04-eml-trees-up-to-depth-5.md](doc/04-eml-trees-up-to-depth-5.md) — Complete census and integrability analysis of EML trees through Depth 5
