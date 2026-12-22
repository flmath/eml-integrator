# 6. Classical Risch (SymPy & Mathematica) vs. New EML & Native Rust Architecture

A natural question when examining `eml-integrator` is:

> **Which algorithms in this system come from classical Risch integration (as implemented in SymPy, Mathematica, and Axiom/FriCAS), which parts are genuinely new, and what concrete advantages come from (a) the EML single-operator calculus and (b) a zero-dependency native Rust implementation?**

This document answers each of those questions directly, separating classical computer-algebra foundations from the new EML, quotient-dissolution, exact-cover, and systems-level contributions.

![Classical CAS Risch vs Native Rust EML Integrator](../assets/classical-risch-vs-eml.svg)

---

## 6.1 Master Attribution Matrix: Classical vs. New

| Pipeline Component | Lineage | In SymPy (`sympy.integrals`)? | In Mathematica (`Integrate`)? | What Is New or Adapted in `eml-integrator`? |
| :--- | :--- | :--- | :--- | :--- |
| **Universal `{1, x, eml}` Input/Output Representation** ([`src/eml.rs`](../src/eml.rs)) | **New** (Odrzywołek, 2026) | **No** (25+ AST classes) | **No** (`Plus`, `Times`, `Power`, `Sin`, …) | Hash-consed `EmlDag` representing all constants, arithmetic, radicals, trig, and exp-log via one binary gate $\operatorname{eml}(x,y)=e^x-\ln y$. |
| **Zero-Safe & Strip-Safe Complex EML Compilation** ([`src/eml.rs`](../src/eml.rs)) | **New** | **No** | **No** | Avoids $\ln(0)$ via zero-free $-1=(e-1)-e$ and $1-v=\operatorname{eml}(0,e^v)$, plus bounded half-angle `ArcTan` and 4-gate $e^2$-strip scaling so $\lvert \operatorname{Im}(v) \rvert > \pi$ never wraps modulo $2\pi i$. |
| **7-Rule EML Dissolver & `ComplexBall` Zero-Oracle** ([`src/simplify.rs`](../src/simplify.rs)) | **New** (informed by Richardson 1997) | **No** (SymPy `simplify` stalls on deep raw `eml` trees) | **No** (no built-in Universal Log `eml` rule) | Universal Log rule $\operatorname{eml}(A,\operatorname{eml}(\operatorname{eml}(A,B),1)) \to \ln B$ for arbitrary $A(x)$, Rule R6 $\exp(a-\ln b)\to e^a/b$, and outward-rounded complex ball zero certification. |
| **Recursive Polynomials & Subresultant PRS GCD** ([`src/poly.rs`](../src/poly.rs)) | **Classical** (Collins 1967, Brown 1971) | **Yes** (`sympy.polys`) | **Yes** (C polynomial kernel) | Clean zero-dependency Rust `RecPoly` / `RecRat` over exact Gaussian rationals $\mathbb{Q}(i)$ (`GaussRat`) with strict constant-before-$x$-before-tower `VarId` ordering. |
| **Risch Structure Theorem Tower Builder** ([`src/risch.rs`](../src/risch.rs)) | **Classical** (Ax 1971, Risch 1975, Bronstein) | **Yes** (`DifferentialExtension`) | **Yes** (transcendental preprocessor) | Adapted to auto-split height-mixed EML exponents $\exp(u_{\text{low}}+u_{\text{high}})$ and register EML constant subtrees ($D(c)=0$) below `var_x`. |
| **Hermite Reduction & Yun Squarefree** ([`src/risch.rs`](../src/risch.rs)) | **Classical** (Hermite 1872, Risch 1969, Yun 1976) | **Yes** (`hermite_reduce`) | **Yes** | Identical classical Bezout pole-multiplicity reduction in $K_{k-1}[\theta_k]$. |
| **Rothstein–Trager Resultant & Constant Split** ([`src/risch.rs`](../src/risch.rs)) | **Classical + D5 Adaptation** (1976, 1990) | **Partial** (emits unevaluated `RootSum` on deg $\ge 3$) | **Yes** (algebraic root objects / radicals) | Adds degree-drop sign-corrected monic Sylvester resultants, full $\mathbb{Z}[i]$ Gaussian-rational root scaling, and **in-place D5 `ModCPoly` shifted biquadratic & Ferrari quartic traces** via Newton power sums (no `RootSum` leftovers, no tower mutation). |
| **Logarithmic IBP & Risch–Norman Linear RDE** ([`src/risch.rs`](../src/risch.rs)) | **Classical + Quotient Adaptation** (Bronstein, Norman–Moore 1977) | **Split** (`risch.py` vs. heuristic `heurisch.py`) | **Yes** | Combines Bronstein Thm 5.2.1 log degree-increment lifting (matching split complex logs) with **RREF quotient-space projection** $K = \mathcal{I}_{\text{elem}}(K) \oplus \mathcal{R}$. |
| **Canonical Non-Integrable Quotient Split + Liouville Proofs** ([`src/risch.rs`](../src/risch.rs)) | **New Output Architecture** | **No** (returns opaque `Integral(f, x)`) | **No** (exits to `Erf`, `Ei`, `PolyLog` without proof) | Simultaneously peels maximal elementary `integrable_part`, minimal `irreducible_kernel`, and explicit `LiouvilleObstruction` proof certificate. |
| **Algebraic & Pseudo-Elliptic Rationalization** ([`src/algebraic.rs`](../src/algebraic.rs)) | **Classical Math + Targeted Engine** (Euler, Chebyshev, Abel 1826) | **Partial** (`manualintegrate`; misses Charlwood `#5` & several IBP/quartics) | **Yes** (broad algebraic/elliptic tables + Rubi-like rules) | 9 targeted rationalization strategies including order-3 pseudo-elliptic biquadratic torsion $w = x\sqrt{x^4 + 3ax^2 + 3a^2}$, solving **50 / 50** Charlwood benchmark problems. |
| **Elementary Back-Simplifier** ([`src/elementary.rs`](../src/elementary.rs)) | **Classical** (Euler, Lazard–Rioboo 1990) | **Yes** (`log_to_real`) | **Yes** (`ComplexExpand` / real post-pass) | Reconstructs real `Sin`, `Cos`, conjugate-log `ArcTan`, `ArcSin`, and `Sqrt` from complex exp-log antiderivatives. |
| **Knuth DLX Exact-Cover Minimum-Gate EML Tiler** ([`src/dlx.rs`](../src/dlx.rs)) | **New** (Knuth DLX 2000 applied to EML 2026) | **No** | **No** | Models EML circuit synthesis as weighted 0-1 Exact Cover over AST operator columns, achieving **5×–9× gate compression**. |

---

## 6.2 What Comes From Classical Risch, SymPy, and Mathematica

The core algebraic decision engine in Phases 3 and 4 stands directly on the shoulders of the classical differential-algebraic lineage established between 1967 and 2005:

### 1. Transcendental Differential Towers & Risch's Structure Theorem

Just like SymPy's `sympy.integrals.risch.DifferentialExtension` and Mathematica's transcendental Risch preprocessor, `eml-integrator` lowers trigonometric and hyperbolic expressions into complex exponentials and logarithms and builds an algebraically independent tower:

$$
K_0 = C(x) \subset K_1 = K_0(\theta_1) \subset \dots \subset K_n = K_{n-1}(\theta_n).
$$

Using **Risch's Structure Theorem (1975)** (backed by James Ax's 1971 Differential Schanuel Theorem), candidate generators $\exp(u_k)$ and $\ln(u_k)$ are tested for algebraic dependence over $K_{k-1}$ by solving rational linear systems $D(u_k) = \sum_{j \in L} q_j D(\theta_j)$ and $\frac{D(u_k)}{u_k} = \sum_{j \in E} q_j D(u_j)$ over $\mathbb{Q}$.

### 2. Subresultant PRS GCD, Hermite Reduction, and Rothstein–Trager

Inside each tower level $K_k = K_{k-1}(\theta_k)$, three classical algorithms are shared verbatim in mathematical spirit with SymPy, Mathematica, and FriCAS:

- **Collins–Brown Subresultant Polynomial Remainder Sequences (1967–1971):** Computes exact multivariate polynomial GCDs without exponential coefficient blowup.
- **Hermite Reduction (1872 / Risch 1969) + Yun's Squarefree Factorization (1976):** Eliminates all multiple poles $B_m^m$ ($m \ge 2$) using rational Bezout identities without factoring polynomials into roots.
- **Rothstein–Trager Resultant (1976) & Lazard–Rioboo (1990):** Computes $R(c) = \operatorname{Res}_t(A_1(t) - c\,D(B_1(t)), B_1(t))$, uses Bronstein's differential GCD to isolate constant residues $D(c) = 0$, and pairs complex-conjugate logarithms $c\ln(A + iB) - c\ln(A - iB)$ back into real $\arctan(B/A)$ expressions.

### 3. Where SymPy, Mathematica, FriCAS, and `eml-integrator` Diverge on Algebraic & RDE Steps

Understanding how major computer algebra systems actually implement Risch is essential, because **no mainstream system implements Risch as a single monolithic algorithm**:

- **How SymPy works (`risch.py` vs. `heurisch.py` vs. `manualintegrate.py`):**
  - SymPy's `risch.py` implements Bronstein's recursive transcendental Risch algorithm (including recursive SPDE / coupled RDE reduction) **strictly for pure exp-log towers**. The moment an integrand contains an algebraic radical such as $\sqrt{1 + x^2}$ or $\sqrt{\cos^4 x + \cos^2 x + 1}$, `risch.py` aborts and hands off to `heurisch.py` and `manualintegrate.py`.
  - SymPy's `heurisch.py` implements the **Risch–Norman algorithm** (Norman & Moore, 1977): a global linear system over all tower variables simultaneously. While fast on many examples, `heurisch` **cannot prove non-integrability** — when it fails, SymPy returns an unevaluated `Integral(...)` with no distinction between "provably non-elementary" and "missed degree bound or missing algebraic substitution" (for instance, SymPy fails to find an elementary antiderivative for Charlwood `#5` and times out or stalls on several nested Charlwood problems).
- **How Mathematica works (`Integrate`):**
  - Mathematica combines transcendental Risch, Risch–Norman, Gröbner/algebraic-curve reductions, and a massive proprietary library of special-function representations (`Erf`, `Ei`, `LogIntegral`, `PolyLog`, `EllipticF`, `EllipticPi`, `AppellF1`, `MeijerG`).
  - Because Mathematica's goal is *closed-form expression in the extended special-function universe*, it willingly leaves the elementary function ring whenever an elementary integral does not exist — rather than proving *why* no elementary antiderivative exists or projecting onto a canonical elementary quotient space.
- **Honest Boundary on Algebraic Curves (Trager 1984 / Bronstein 1990 vs. `src/algebraic.rs`):**
  - Full decision of elementary integrability over arbitrary higher-genus algebraic curves requires Barry Trager's 1984 algebraic Risch algorithm (integral bases, Puiseux series at infinity, Riemann–Roch divisor spaces, and bounding torsion order on Jacobian varieties — implemented most completely in **Axiom/FriCAS**).
  - `eml-integrator` does *not* implement general Riemann–Roch Jacobian torsion arithmetic for arbitrary genus-$g$ curves; instead, `src/algebraic.rs` implements **9 targeted algebraic & pseudo-elliptic rationalization families** (Euler & stereographic quadratics, trig-radical reductions, shifted linear radical differences, binomial radicals, palindromic quartics, transcendental-algebraic IBP, and Abel's order-3 pseudo-elliptic biquadratic torsion $w = x\sqrt{x^4 + 3ax^2 + 3a^2}$), reducing all **50 / 50** problems in Kevin Charlwood's 2008 CAS benchmark suite to exact pure exp-log Risch towers.

---

## 6.3 What Is Genuinely New in `eml-integrator` (and What It Gives)

Five architectural and algorithmic pieces in `eml-integrator` are genuinely new relative to SymPy, Mathematica, and classical Risch textbooks:

### 1. Singularity-Free & Strip-Safe Compilation into Odrzywołek's Universal EML Operator

Odrzywołek (arXiv:2603.21852, 2026) proved mathematically that $\operatorname{eml}(x, y) = \exp(x) - \ln(y)$ with leaves $\lbrace 1, x \rbrace$ is functionally complete for elementary functions, but turning that existence proof into a working symbolic compiler exposed **two severe complex-analytic pitfalls** solved in [`src/eml.rs`](../src/eml.rs):

- **Pitfall A — Synthetic $\ln(0)$ Singularities:** Naive EML formulas for subtraction ($u - v = \operatorname{eml}(\ln u, \exp v)$) and negation ($-v = \operatorname{eml}(\ln(1 - v), e)$) blow up dynamically whenever $u = 0$ or $v = 1$ (e.g., when an algebraic constant subexpression like $2(\sqrt{2}/2)^2 - 1$ evaluates to $0$). `EmlDag` eliminates these via zero-free constant construction ($-1 = (e-1) - e$, $1 - v = \operatorname{eml}(0, \exp v)$) and constant-cancellation pre-folding.
- **Pitfall B — Principal-Branch $2\pi i$ Wrapping on $\lvert \operatorname{Im}(v) \rvert > \pi$:** In complex arithmetic, $\operatorname{eml}(\ln u, \exp v) = u - \operatorname{Log}(\exp v)$ **silently wraps** $\operatorname{Im}(v)$ **modulo** $2\pi i$ whenever $\lvert \operatorname{Im}(v) \rvert > \pi$. For example, naive compilation of $\arctan(w) = \frac{1}{2i}\ln\frac{1 + iw}{1 - iw}$ fails for every real $\lvert w \rvert > \pi$, and complex constants like $-4 - 4i$ wrap $-4i \to (2\pi - 4)i$. `EmlDag` introduces:
  1. **Bounded half-angle `ArcTan` lowering:** $h(w) = \frac{w}{1 + \sqrt{1 + w^2}} \in (-1, 1)$, so $\lvert \operatorname{Im}(i\,h(w)) \rvert < 1 < \pi$ across **all** $w \in (-\infty, +\infty)$; and
  2. **4-gate $e^2$-strip scaling (`scale_down_e2`, `scale_up_e2`):** Computes $u \pm v = e^2(u/e^2 \pm v/e^2)$ via $\operatorname{eml}(\ln 3, u)$ without $\ln(\ln u)$ poles at $u = 1$, widening the wrap-free complex strip from $\pi \approx 3.14$ to $e^2\pi \approx 23.2$.

### 2. The 7-Rule Bottom-Up EML Dissolver & Complex Ball Zero-Oracle

Standard CAS simplifiers (`sympy.simplify`, Mathematica `Simplify`) are not designed for raw EML trees: feeding depth-5 EML trees with nested `eml(A, eml(eml(A, B), 1))` subtrees into general CAS simplifiers causes exponential expression swell or unsimplified branch-cut guards. [`src/simplify.rs`](../src/simplify.rs) introduces a dedicated **7-rule bottom-up EML rewrite system**:

- **Universal Log Cancellation (Rule R3):** Collapses $\operatorname{eml}(A, \operatorname{eml}(\operatorname{eml}(A, B), 1)) \to \ln(B)$ in $O(1)$ DAG node lookups for *arbitrary variable-dependent subtrees* $A(x)$, collapsing depth-5 trees directly to depth 0 or 1.
- **Multiplicative Dissolution (Rule R6):** Dissolves invisible divisions and products hidden inside pure EML compositions ($\exp(c + \sum \alpha_i + \sum q_j \ln \beta_j) \to e^c (\prod \beta_j^{q_j}) \prod \exp(\alpha_i)$).
- **Ball Interval Constant Certification:** Pairs symbolic simplification with outward-rounded `ComplexBall` interval evaluation (`src/num.rs`) to certify $T_c \neq 0$ unconditionally (the numerical half of Richardson's Schanuel semi-decision procedure) while trapping genuine $\ln(0)$ trees as `DOMAIN_ERROR`.

### 3. Canonical Quotient-Space Dissolution ($K = \mathcal{I}_{\text{elem}}(K) \oplus \mathcal{R}$) with Liouville Proof Certificates

When given a non-elementary integral such as $\int \big((2 - 2x^2)e^{-x^2}\big)dx$ or $\int \operatorname{eml}(\operatorname{eml}(x, 1), x)\,dx = \int (e^{e^x} - \ln x)\,dx$:

- **SymPy** returns the entire input unintegrated: `Integral((2 - 2*x**2)*exp(-x**2), x)`.
- **Mathematica** introduces non-elementary special functions: `x*Exp[-x^2] + (Sqrt[Pi]*Erf[x])/2`.
- **`eml-integrator`** projects $f \in K$ modulo the exact elementary derivative subspace $\mathcal{I}_{\text{elem}}(K)$ via RREF reduction of the Risch–Norman differential operator matrix $L(y) = D(y) + f_{\text{coeff}} y$ and Galois-trace subtraction in Rothstein–Trager, returning **all three elementary components**:
  1. **Maximal elementary integrable piece:** $F_{\text{part}}(x) = x e^{-x^2}$ (compiled to both elementary syntax and a minimal DLX EML tree),
  2. **Minimal-degree canonical non-integrable kernel:** $\int e^{-x^2}\,dx$,
  3. **Explicit Liouville Obstruction Certificate:** Pinpointing the exact RDE or non-constant Rothstein–Trager resultant root that forbids an elementary antiderivative, verified numerically via $D(F_{\text{part}}) + r_{\text{irred}} = f$.

Crucially, because the residual projection $\Pi : K \to \mathcal{R}$ is linear and canonical, sums of non-integrable branches whose obstructions cancel (such as $\frac{1}{\ln x} - \frac{1}{(\ln x)^2} = D(x/\ln x)$) automatically yield $\Pi(f) = 0$ and integrate completely.

### 4. In-Place D5 Quotient-Field Shifted Biquadratic Rothstein–Trager (`ModCPoly`)

In problems such as Charlwood `#4`, `#8`, `#13`, `#45`, and `#50`, the Rothstein–Trager resultant $S(c) = 0$ has irreducible degree-4 constant factors (nested radicals like $\sqrt{\frac{-1 \pm \sqrt{5}}{2}}$ or shifted biquadratics $(c - \frac{1}{4})^4 + p(c - \frac{1}{4})^2 + q = 0$).

- SymPy leaves these as opaque `RootSum(Poly(...), Lambda(c, c*log(...)))` objects.
- Adjoining radical constants directly into `TowerEnv` mid-integration can violate variable ordering or split GCDs.
- [`src/risch.rs`](../src/risch.rs) solves this cleanly in-place via **`ModCPoly`** (univariate polynomials over the commutative quotient ring $K_k[c]/(S(c))$), applying Tschirnhaus shifts $c = u - a_3/4$ and Ferrari's resolvent cubic, computing **exact rational Galois traces inside $K_k$ via Newton's power-sum identities** ($4 w_0 + s_1 w_1 + s_2 w_2 + s_3 w_3$), and normalizing negative constant radicands (`branch_safe_const_sqrt`) off the $(-\infty, 0]$ branch cut.

### 5. Knuth's Dancing Links (DLX) Exact-Cover Minimum-Gate EML Synthesis

Classical Risch integrators end at a multi-operator rational/logarithmic AST. To close the algebraic loop

$$
T_f \in \operatorname{EML} \;\xrightarrow{\;\int\;}\; T_F \in \operatorname{EML}
$$

without the $5\times$–$10\times$ gate explosion of naive macro expansion, [`src/dlx.rs`](../src/dlx.rs) formulates EML code generation as a **minimum-cost 0-1 Exact Cover problem**:

- **Two-Level DLX Exact-Cover Synthesis:** First runs `DlxSolver` on $m$-term commutative `Add` groups (`pair_add_summands_dlx`) to pair $+\exp(A)$ with $-\ln(B)$ across arbitrary permutations, then tiles every primitive `Exp`, `Ln`, and `Sub` column in compositional $\le 40$-operator chunks (with recursive `Pow` tiling and reference-counted CSE DAG memoization so shared subexpressions are tiled once).
- Multi-operator EML idioms (`eml(A, B) = exp(A) - ln(B)` covering 3 columns at cost 1; `eml(eml(A, B), 1) = exp(exp(A))/B` covering 4 columns at cost 2; `eml(1, B) = e - ln(B)` at cost 1, etc.) form candidate rows in a **4-way toroidal doubly linked list (`DlxSolver`)**, while complex subtractions use $e^2$-strip scaling (`sub_complex_safe`) so $\lvert \operatorname{Im}(B) \rvert > \pi$ never wraps modulo $2\pi i$.
- Algorithm X with Minimum-Remaining-Values (MRV) column selection and branch-and-bound pruning finds the minimum-gate EML circuit tiling across expressions of arbitrary size (verified directly on all 50 Charlwood antiderivatives).

---

## 6.4 What the Native Zero-Dependency Rust Implementation Gives

Implementing the entire engine natively in **zero-dependency Rust** (`[dependencies]` completely empty in [`Cargo.toml`](../Cargo.toml)) provides four concrete systems advantages over Python-based CAS engines (SymPy) and monolith C++/Wolfram kernels (Mathematica):

1. **Order-of-Magnitude Speed & Zero Startup Latency:**
   - Polynomial subresultant PRS GCDs, Rothstein–Trager Sylvester determinants, RREF Gaussian elimination over $\mathbb{Q}(i)$, and DLX backtracking allocate flat cache-friendly `Vec` arenas compiled with LLVM `release` optimizations.
   - All **50 Charlwood 2008 benchmark problems** — including triple-verification (elementary derivative, reference constant-difference, and pure `{1, x, eml}` DAG derivative) — execute end-to-end in **~6.3 seconds (~126 ms per problem)**, and all 581 exhaustive EML census & Depth-5 Atlas tests finish in under a minute.
2. **Self-Contained Static Portability (~2 MB Binary, Zero Supply-Chain / FFI Risk):**
   - No Python interpreter, no `gmp`/`mpfr`/`flint` C shared libraries, and no external crates with `build.rs` host C-compiler requirements.
   - Links directly with `rust-lld` into a standalone static `x86_64-unknown-linux-musl` executable (and compiles unmodified to `wasm32-unknown-unknown` for browser/edge symbolic math or embedded theorem-proving Sandboxes).
3. **Compile-Time Exhaustiveness & Runtime Self-Verification:**
   - Rust's algebraic `enum` types (`Expr`, `EmlNode`, `IntegrationReport`, `LiouvilleObstruction`) enforce at compile time that every non-integrable return carries an explicit obstruction certificate, while Phases 4–6 verify $D(F) + r = f$ numerically before returning `verified: true`.
4. **Deterministic Memory & Arena Hash-Consing:**
   - `EmlDag` represents every EML node as a 16-byte `Copy` enum `(NodeId, NodeId)` interned in a flat contiguous vector, enabling million-gate tree unfolding counts (`tree_gate_count`) and memoized complex/ball evaluations in microseconds without garbage-collection pauses.

---

## 6.5 What the EML Representation Gives (and Its Honest Trade-Offs)

Why represent elementary functions with Odrzywołek's single operator $\operatorname{eml}(x, y) = e^x - \ln y$ at all, instead of only using traditional 25-operator CAS expressions?

### Four Unique Advantages of EML

1. **Direct Structural Isomorphism With Liouville's Theorem:**
   - Traditional CAS ASTs require dozens of heterogeneous differentiation rules. Every EML node obeys **one universal differentiation law**:

$$
D\big(\operatorname{eml}(L, R)\big) = D(L)\,\exp(L) - \frac{D(R)}{R}.
$$

   - Compare this directly against Liouville's equation $f = D(v_0) + \sum c_i \frac{D(u_i)}{u_i}$: **every right branch in an EML tree is already a pure Liouville logarithmic derivative** $-D(R)/R$, **and every left branch is an exponential multiplier** $+D(L)e^L$.
2. **Automatic Unification of the Entire Elementary Vocabulary:**
   - Trigonometry, hyperbolics, inverse trigonometry, radicals, rational arithmetic, and constants ($e, \pi, i, \mathbb{Q}$) all collapse into **one homogeneous operator grammar**. Identities that look unrelated in surface syntax (Euler's $e^{ix}$ formulas, hyperbolic-log identities, power-log cancellations) reduce uniformly under the same 7 bottom-up EML rules.
3. **Exact Combinatorial Enumerability & Exhaustive Integrator Verification:**
   - In a traditional 25-operator CAS with arbitrary integer literals, "test every elementary function of size $k$" is ill-defined (infinitely many trees exist even at size 1).
   - Because EML has **one binary operator and two leaves** $\lbrace 1, x \rbrace$, the set of all syntactic functions of gate count $k$ is **finite and Catalan-enumerable** ($C_k \cdot 2^{k+1} = 2, 4, 16, 80, 448, 2688, \dots$). This makes it possible to test and verify an integrator on **100% of the function space** up to a given gate budget (as done in [Document 4](04-eml-trees-up-to-depth-5.md) and [`tests/integration_suite.rs`](../tests/integration_suite.rs)).
4. **"The NAND Gate of Elementary Analysis" (Uniform Circuit Target):**
   - Just as digital logic synthesis compiles rich HDL programs down to uniform **NAND/NOR netlists** for hardware execution, formal equivalence checking, and gate minimization, compiling elementary functions and their antiderivatives (via DLX) into hash-consed **`eml` netlists** gives formal proof kernels, SIMD/GPU batch evaluators (which need only one vectorized kernel `exp(a) - ln(b)`), and neuro-symbolic tree models a minimal, uniform instruction set.

### Honest Trade-Offs of Pure EML (and Why Hybrid EML + Risch Tower Wins)

Pure raw EML trees also have two inherent costs if used *without* an intermediate polynomial tower:

1. **Arithmetic Depth Expansion:** Elementary rational arithmetic ($x + 1$, $\frac{1}{2}x^2$) requires depth 4–8 in pure `{1, x, eml}` gates, so polynomial GCDs and resultants should **never** be executed directly by pattern-matching raw `eml` gates — they belong in `RecPoly` / `RecRat` after Phase 2's Rule R6 dissolves $\exp(a - \ln b) \to e^a / b$.
2. **Complex Principal-Branch Strips:** Representing subtraction as $u - \operatorname{Log}(\exp v)$ requires keeping $\lvert \operatorname{Im}(v) \rvert < \pi$ (solved by our bounded half-angle `ArcTan` and $e^2$-strip scaling) and obscures human readability if printed solely as nested `eml(...)` calls.

`eml-integrator` resolves both trade-offs through its **hybrid three-layer design**:

- **EML at the outer boundary** (universal input normalization, constant/log collapse, exhaustive Catalan testability, and DLX minimum-gate `{1, x, eml}` circuit synthesis);
- **Risch–Rothstein–Trager polynomial quotient algebra in the core** (`RecPoly` / `RecRat` / `ModCPoly` for fast, exact integration and Liouville non-integrability proofs); and
- **Lazard–Rioboo elementary back-simplification at the presentation layer** (`Sin`, `Cos`, `ArcTan`, `ArcSin`, `Sqrt` in Mathematica & SymPy syntax for immediate human readability).
