# 5. Phase-by-Phase Architecture, Algorithms, and Input/Output Reference

This document walks through the complete software architecture of `eml-integrator` phase by phase — detailing **what each phase does**, **the exact symbolic and combinatorial algorithms used**, **the input and output data structures at every boundary**, and **concrete worked examples** across all three outcome regimes (`ELEMENTARY_INTEGRABLE`, `NOT_ELEMENTARY_INTEGRABLE`, and `DOMAIN_ERROR`).

![EML Symbolic Integrator End-to-End 6-Phase Pipeline](../assets/pipeline-architecture.svg)

---

## Overview of the Pipeline Modules

| Phase | Rust Module(s) | Core Algorithms | Input Type | Output Type |
| :--- | :--- | :--- | :--- | :--- |
| **Frontend** | [`src/parser.rs`](../src/parser.rs), [`src/ast.rs`](../src/ast.rs), [`src/num.rs`](../src/num.rs) | Multi-dialect Pratt parser (Mathematica, SymPy, EML); arbitrary-precision `BigInt`, `BigRat`, `GaussRat` | `&str` + `InputFormat` | `Result<Expr, ParseError>` |
| **Phase 1** | [`src/eml.rs`](../src/eml.rs) | Zero-safe `Expr -> EML` compiler, structural hash-consing, bounded half-angle `ArcTan`, $e^2$-scaled complex strip | `&Expr` | `EmlDag` + root `NodeId` |
| **Phase 2** | [`src/simplify.rs`](../src/simplify.rs), [`src/num.rs`](../src/num.rs) | 7-rule bottom-up EML rewrite system, Multiplicative Dissolution (R6), `ComplexBall` interval zero-oracle | `&EmlDag` + `NodeId` | `Result<SimpExpr, SimplifyError>` |
| **Phase 3** | [`src/algebraic.rs`](../src/algebraic.rs), [`src/poly.rs`](../src/poly.rs), [`src/risch.rs`](../src/risch.rs) | 9-family algebraic & pseudo-elliptic rationalizer; Collins–Brown subresultant GCD; Risch Structure Theorem tower builder | `&Expr` | `(TowerEnv, VarId, RecRat)` |
| **Phase 4** | [`src/risch.rs`](../src/risch.rs) | Hermite Reduction, Rothstein–Trager Resultant ($\mathbb{Q}(i)$, quadratic, D5 biquadratic), Log IBP (Bronstein 5.2.1), Risch–Norman RDE projection | `RecRat` in $K_n$ | `TowerDecomposition` |
| **Phase 5** | [`src/elementary.rs`](../src/elementary.rs), [`src/dlx.rs`](../src/dlx.rs) | Euler trig & Lazard–Rioboo `ArcTan` back-simplifier; Knuth's Dancing Links (DLX) minimum-cost Exact-Cover AST tiler | `&Expr` | Elementary `Expr` + minimal `EmlDag` |
| **Phase 6** | [`src/lib.rs`](../src/lib.rs), [`src/main.rs`](../src/main.rs) | Multi-point complex & connected-interval real finite-difference derivative verification; CLI & JSON formatters | Candidate antiderivative & residual | `IntegrationReport` |

---

## Frontend: Multi-Dialect Parsing & Exact Number Rings

**Files:** [`src/parser.rs`](../src/parser.rs), [`src/ast.rs`](../src/ast.rs), [`src/num.rs`](../src/num.rs)

### What Is Done

Before entering the EML pipeline, input strings from **Mathematica** (`InputForm` and `FullForm`), **SymPy**, or **raw EML** (`eml(L, R)`) are parsed into a unified symbolic `Expr` abstract syntax tree backed by zero-dependency arbitrary-precision arithmetic.

### Algorithms & Data Structures

1. **Exact Arithmetic Tower ([`src/num.rs`](../src/num.rs)):**
   - `BigInt`: Arbitrary-precision signed integer in base $2^{32}$ limbs (`Vec<u32>`) with Euclidean division and binary/Euclidean GCD.
   - `BigRat`: Canonical reduced rational $\mathbb{Q}$ (`gcd(num, den) == 1`, `den > 0`).
   - `GaussRat`: Exact Gaussian rational field $\mathbb{Q}(i) = \lbrace a + b i \mid a, b \in \mathbb{Q} \rbrace$, enabling unified complex rational algebra without adjoining $i$ as a polynomial variable.
   - `Complex64` & `ComplexBall`: Double-precision complex evaluator (canonicalizing IEEE-754 `-0.0 -> +0.0` on branch cuts) and outward-rounded complex midpoint-radius ball intervals $[c \pm r]$ for unconditional non-zero constant certification.
2. **Multi-Dialect Pratt Parser ([`src/parser.rs`](../src/parser.rs)):**
   - **Auto-detection (`InputFormat::Auto`):** Detects Mathematica brackets (`Sin[x]`, `^`, implicit multiplication `2 x Exp[x]`, `FullForm` heads `Plus[...]`, `Times[...]`, `Power[E, x]`), SymPy calls (`**`, `sp.sin(x)`, `Rational(p, q)`, two-argument `log(x, b)`), or strict `eml(L, R)` trees.
   - Supports the full elementary vocabulary: `Exp`, `Log`/`Ln`, `Sqrt`, `Sin`, `Cos`, `Tan`, `Sec`, `Csc`, `Cot`, `Sinh`, `Cosh`, `Tanh`, `ArcSin`, `ArcCos`, `ArcTan`, `ArcSec`, `ArcCsc`, `ArcCot`, `ArcSinh`, `ArcCosh`, `ArcTanh`, and `EML`/`eml`.

### Input & Output Example

- **Inputs (all three parse to equivalent AST semantics):**
  - Mathematica: `"Sin[x]^2"`, `"Plus[Times[2, x], Power[E, x]]"`, `"Cos[x]^2/Sqrt[Cos[x]^4 + Cos[x]^2 + 1]"`
  - SymPy: `"sp.sin(x)**2"`, `"Rational(3, 4)*x**3 - x"`, `"1/log(x) - 1/log(x)**2"`
  - Raw EML: `"eml(eml(1, x), 1)"`
- **Output:** `Expr` enum (`Rat`, `ConstE`, `ConstPi`, `ConstI`, `Var`, `Add`, `Sub`, `Mul`, `Div`, `Pow`, `Exp`, `Ln`, `Sqrt`, `Sin`, `Cos`, `Tan`, `Sinh`, `Cosh`, `Tanh`, `Asin`, `Acos`, `Atan`, `Eml`).

---

## Phase 1: Zero-Safe Hash-Consed EML DAG Compilation

**File:** [`src/eml.rs`](../src/eml.rs)

### What Is Done

Compiles any valid elementary `Expr` into a pure Odrzywołek **EML Directed Acyclic Graph (`EmlDag`)** over the two-leaf grammar:

$$
T ::= 1 \;\mid\; x \;\mid\; \operatorname{eml}(T, T), \qquad \operatorname{eml}(u, v) = \exp(u) - \ln(v),
$$

while guaranteeing **zero synthetic $\ln(0)$ singularities** and **zero $2\pi i$ principal-branch wrapping** on real domains.

### Algorithms Used

1. **Structural Hash-Consing (`intern: HashMap<EmlNode, NodeId>`):**
   - Leaf `1` is pinned at `NodeId(0)` and leaf `x` at `NodeId(1)`.
   - Every internal gate `Eml(left, right)` is deduplicated on allocation in $O(1)$ amortized time, turning exponentially wide expression trees with shared subexpressions into compact linear-sized DAGs (formatted using topological `let t1 = ... in eml(...)` bindings when shared gates exceed the inline threshold).
2. **Singularity-Free EML Constant & Arithmetic Primitives:**
   - $e = \operatorname{eml}(1, 1)$
   - $0 = \operatorname{eml}(1, \operatorname{eml}(\operatorname{eml}(1, 1), 1)) = e - \ln(e^e)$
   - $\exp(u) = \operatorname{eml}(u, 1)$ and $\ln(u) = \operatorname{eml}(1, \operatorname{eml}(\operatorname{eml}(1, u), 1))$
   - $1 - v = \operatorname{eml}(0, \exp(v))$ (globally free of $\ln(0)$ for all $v \in \mathbb{C}$)
   - $-1 = (e - 1) - e = \operatorname{eml}(\ln(\operatorname{eml}(1, e)), \exp(e))$ (avoids $\ln(0)$ since $e - 1 \neq 0$)
   - Binary integer synthesis `const_bigint(n)` via $O(\log \lvert n \rvert)$ halving, plus $i\pi = \ln(-1)$ and $i = \exp(\frac{1}{2}\ln(-1))$.
   - Zero-folding shortcuts in `add`, `sub`, `mul`, `div`, plus constant cancellation pre-folding so algebraic zero constants (such as $2(\sqrt{2}/2)^2 - 1 = 0$) collapse directly to `zero()` rather than entering $\ln(0)$.
3. **Strip-Safe Trigonometric & Complex Lowering:**
   - Naive lowering $\arctan(w) = \frac{1}{2i}\ln\frac{1 + iw}{1 - iw}$ wraps modulo $2\pi i$ inside $1 - iw = \operatorname{eml}(0, \exp(iw))$ whenever $\lvert w \rvert > \pi$. Instead, `EmlDag` compiles `Atan(w)` via the bounded half-angle identity:

$$
\arctan(w) = \frac{1}{i}\ln\left(\frac{1 + i\,h(w)}{1 - i\,h(w)}\right), \qquad h(w) = \frac{w}{1 + \sqrt{1 + w^2}} \in (-1, 1),
$$

   keeping $\lvert \operatorname{Im}(i\,h(w)) \rvert < 1 < \pi$ across the **entire real line** $w \in (-\infty, +\infty)$.
   - For complex antiderivatives containing $i$ (`compile_expr_strip_safe`), additive terms are scaled by $e^{-2}$ and $e^{2}$ in 4 gates (`scale_down_e2`, `scale_up_e2` without $\ln(\ln u)$), widening the principal-branch strip from $\lvert \operatorname{Im}(v) \rvert < \pi$ to $\lvert \operatorname{Im}(v) \rvert < e^2 \pi \approx 23.2$.

### Input & Output Example

- **Input:** `Expr` for `x * exp(x)`
- **Output:** `EmlDag` with `16` unique `eml` gates (depth `9`):
  ```text
  let t1 = eml(1, eml(eml(1, 1), 1));
      t2 = eml(1, eml(eml(1, x), 1))
  in eml(eml(t2, eml(eml(1, eml(t1, eml(x, 1))), 1)), 1)
  ```

---

## Phase 2: 7-Rule Bottom-Up EML Simplification & Domain Checking

**Files:** [`src/simplify.rs`](../src/simplify.rs), [`src/num.rs`](../src/num.rs)

![EML Binary Tree Polarity and Multiplicative Dissolution](../assets/eml-tree-dissolution.svg)

### What Is Done

Traverses the hash-consed `EmlDag` bottom-up (memoized per `NodeId`) to:

1. Trap any malformed raw EML tree whose right branch simplifies identically to $0$ ($\ln(0) \to$ `DOMAIN_ERROR`);
2. Cancel hidden zero identities ($e^A - \ln(\exp(e^A)) \equiv 0$) and Universal Logarithm templates ($\operatorname{eml}(A, \operatorname{eml}(\operatorname{eml}(A, B), 1)) \to \ln B$); and
3. Dissolve nested $\exp(\dots - \ln b)$ chains into explicit rational products, quotients, and powers (**Rule R6**).

### Algorithms Used

1. **Memoized Bottom-Up DAG Rewriting (`SimpExpr`):**
   - Represents simplified subgraphs in flat normal forms (`Const(GaussRat)`, `ConstE`, `Pi`, `Var`, `LinComb`, `Prod`, `Exp`, `Ln`) so consecutive additions and multiplications flatten and combine rational coefficients immediately.
2. **Multiplicative Dissolution (Rule R6):**
   - Rewrites any exponential of a linear combination containing logarithmic terms into explicit rational factors:

$$
\exp\left(c_0 + \sum_i \alpha_i + \sum_j q_j \ln(\beta_j)\right) \longrightarrow e^{c_0} \left(\prod_j \beta_j^{q_j}\right) \prod_i \exp(\alpha_i), \qquad q_j \in \mathbb{Q}.
$$

   - Also recognizes Euler root-of-unity exponents $\exp(k \cdot \frac{i\pi}{2}) \in \lbrace 1, i, -1, -i \rbrace$ and principal logarithms $\ln(-1) = i\pi$, $\ln(i) = \frac{i\pi}{2}$.
3. **Certified Constant Zero-Equivalence (`is_zero_node`):**
   - Combines exact symbolic simplification to `Const(0)` with conservative complex ball interval arithmetic (`eval_constant_ball`): if $0 \notin \operatorname{Ball}(T_c)$, the subtree is unconditionally certified non-zero ($T_c \neq 0$).

### Input & Output Examples

- **Valid Collapse & Dissolution:**
  - Input EML: `eml(eml(1, x), 1)` ($\exp(e - \ln x)$) $\longrightarrow$ Simplified `Expr`: `exp(exp(1)) / x` ($e^e / x$).
  - Input EML: `eml(x, eml(eml(x, x), 1))` $\longrightarrow$ Simplified `Expr`: `log(x)` ($\ln x$).
- **Malformed Singularity Trap ($k = 4$):**
  - Input EML: `eml(1, eml(1, eml(eml(1, 1), 1)))` ($e - \ln(0)$) $\longrightarrow$ `Err(SimplifyError::DomainErrorLnZero { node: 4 })` $\longrightarrow$ `DOMAIN_ERROR`.

---

## Phase 3: Algebraic & Pseudo-Elliptic Rationalization + Risch Tower Construction

**Files:** [`src/algebraic.rs`](../src/algebraic.rs), [`src/poly.rs`](../src/poly.rs), [`src/risch.rs`](../src/risch.rs)

### What Is Done

Transforms integrands into a **regular transcendental differential tower**:

$$
K_0 = C(x) \subset K_1 = K_0(\theta_1) \subset \dots \subset K_n = K_{n-1}(\theta_n),
$$

where every generator $\theta_k$ is algebraically independent over $K_{k-1}$ and the integrand is represented as an exact canonical multivariate rational fraction `RecRat` $\in K_n$. When the input contains non-integer algebraic radicals ($\sqrt{Q(x)}$), inverse trigonometric functions of radicals, or trigonometric-radical combinations, `src/algebraic.rs` first rationalizes them into exp-log towers.

### Algorithms Used

1. **9-Strategy Algebraic & Trigonometric Rationalizer ([`src/algebraic.rs`](../src/algebraic.rs)):**
   - **Trigonometric-Radical Substitutions:** Pure tangent $u = \tan x$ (`dx = du / (1 + u^2)`), cosine $u = \cos x$ factoring $\sin x\,dx$, sine $u = \sin x$ factoring $\cos x\,dx$, Weierstrass half-angle $t = \tan(x/2)$ with radical square simplification $\sqrt{1 + \sin x} \to (1+t)/\sqrt{1+t^2}$, and nested secant radical substitution $t = \sqrt{\sqrt{\sec x + 1} - \sqrt{\sec x - 1}}$ (Charlwood `#45`).
   - **Shifted Linear Radical Difference:** $t = \sqrt{x + a} - \sqrt{x} \implies x = \frac{(a - t^2)^2}{4 a t^2}$ (Charlwood `#3`, `#48`).
   - **Linear & Fractional-Linear Radicals:** $w = \sqrt{a x + b}$ and $t = \sqrt{1/x - 1}$ (Charlwood `#9`, `#49`).
   - **Single Quadratic Euler & Scaled Weierstrass Substitutions:**
     - Case $a = 1$ ($\sqrt{x^2 + b x + c}$): Euler's 1st substitution $t = x + \sqrt{x^2 + b x + c}$.
     - Case $a < 0, b = 0, c > 0$ ($\sqrt{c - \lvert a \rvert x^2}$): Scaled stereographic substitution $x = \sqrt{c/\lvert a \rvert}\frac{2t}{1 + t^2}$, $\sqrt{Q} = \sqrt{c}\frac{1 - t^2}{1 + t^2}$.
   - **Even-Parity Substitution:** $u = x^2$ whenever $f(x)/x$ or $x \cdot f(x)$ is invariant under $x \mapsto -x$ (Charlwood `#44`).
   - **Binomial Radical Over $x$:** $w = \sqrt{1 + x^n}$ for $R(\sqrt{1 + x^n})/x$ (Charlwood `#7`, `#19`).
   - **Palindromic Quartic Reciprocal Substitution:** $u = x \mp \frac{1}{x}$ for $\frac{1 \pm x^2}{(1 \mp x^2)\sqrt{1 + x^4}}$ (Charlwood `#38`, `#39`).
   - **Order-3 Pseudo-Elliptic Biquadratic Torsion Reduction:** On the genus-1 elliptic curve $y^2 = x^4 + 3 a x^2 + 3 a^2$ satisfying $(x^2 + a)^3 - a^3 = x^2 y^2$, the torsion map $w = x \sqrt{x^4 + 3 a x^2 + 3 a^2}$ satisfies $w^2 + a^3 = (x^2 + a)^3$ and reduces $\int \frac{c_0\,dx}{(x^2 + a)\sqrt{x^4 + 3 a x^2 + 3 a^2}}$ to the rational integral $\int \frac{c_0\,dw}{3(w^2 + a^3)}$ (Charlwood `#5`).
   - **Transcendental-over-Algebraic Integration by Parts:** Reduces $\int L(x) A(x)\,dx = V(x)L(x) - \int V(x)L'(x)\,dx$ when $L'(x)$ is purely algebraic and $V'(x) = A(x)$ is an elementary quadratic/quartic radical derivative (Charlwood `#15`–`#17`, `#21`–`#22`, `#47`, `#49`, `#50`).
2. **Recursive Multivariate Polynomial & Rational Engine ([`src/poly.rs`](../src/poly.rs)):**
   - `RecPoly`: Sparse recursive representation $R[v_0][v_1]\cdots[v_k]$ over $\mathbb{Q}(i)$ (`GaussRat`).
   - **Collins–Brown Subresultant PRS GCD (`RecPoly::gcd`):** Computes exact multivariate polynomial GCDs without exponential intermediate coefficient swell, keeping every `RecRat` fraction reduced (`gcd(num, den) == 1`) with unit-normalized leading Gaussian coefficient.
3. **Risch Structure Theorem Tower Builder (`TowerBuilder` in [`src/risch.rs`](../src/risch.rs)):**
   - **Strict `VarId` Ordering:** Constant parameters ($D(c) = 0$, such as $e$ or $\sqrt{2}$) are registered *first* (`VarId < var_x`), then `var_x` ($D(x) = 1$), and finally tower extensions $\theta_1, \dots, \theta_n$ (`VarId > var_x`).
   - **Algebraic Dependency Elimination:** Before adjoining $\exp(u)$, solves $D(u) = \sum_{j \in L} q_j D(\theta_j)$ over $\mathbb{Q}$ to factor out existing logarithmic powers $\prod u_j^{q_j}$ and splits height-mixed polynomial exponents $\exp(u_{\text{low}} + u_{\text{high}}) = \exp(u_{\text{low}})\exp(u_{\text{high}})$. Before adjoining $\ln(u)$, solves $\frac{D(u)}{u} = \sum_{j \in E} q_j D(u_j)$ over $\mathbb{Q}$ to rewrite $\ln(\tilde{c}\prod \theta_j^{q_j}) = \ln \tilde{c} + \sum q_j u_j$.

### Input & Output Example

- **Input:** `Expr` for `exp(2*x - exp(x))`
- **Output:**
  - `TowerEnv`: `v0 = x` (`MainVar`), `v1 = exp(x)` (`Exp { deriv: v1 }`), `v2 = exp(v1)` (`Exp { deriv: v1 * v2 }`)
  - `RecRat`: `v1^2 / v2` ($\theta_1^2 \theta_2^{-1} \in \mathbb{Q}(i)(x)(\theta_1, \theta_2)$).

---

## Phase 4: Recursive Quotient Dissolution ($K_n = \mathcal{I}_{\text{elem}}(K_n) \oplus \mathcal{R}$)

**File:** [`src/risch.rs`](../src/risch.rs)

![Regular Differential Tower and Quotient Dissolution Engines](../assets/risch-tower-quotient.svg)

### What Is Done

Recursively projects $f \in K_k = K_{k-1}(\theta_k)$ from top level $k = n$ down to $k = 0$ into an **exact integrable antiderivative** `integrable_part` plus a **canonical irreducible non-integrable residual** `residual_rat` and formal **Liouville obstruction certificates**:

$$
f = D\big(F_{\text{part}}\big) + r_{\text{irred}}, \qquad r_{\text{irred}} = 0 \iff f \text{ is elementary integrable.}
$$

Because $r_{\text{irred}}$ is canonical in the quotient space $K / \mathcal{I}_{\text{elem}}(K)$, sums of individually non-integrable terms whose residuals cancel (such as $\frac{1}{\ln x} - \frac{1}{(\ln x)^2}$ or $e^{e^x} + x e^x e^{e^x}$) automatically reduce to `residual_rat == 0`.

### Algorithms Used

1. **Engine 1 — Hermite Reduction (`hermite_reduce`):**
   - Splits $f(\theta_k) = P(\theta_k) + \frac{A(\theta_k)}{B(\theta_k)}$ (extracting $\theta_k = 0$ poles into the Laurent polynomial $P$ when $\theta_k$ is exponential).
   - Computes Yun's squarefree factorization $B = B_1 B_2^2 \cdots B_m^m$ in $K_{k-1}[\theta_k]$ and repeatedly solves Bezout's identity $S \cdot (U D(B_m)) + T \cdot B_m = A$ via `UniPoly::ext_gcd` to peel rational antiderivative pieces $\frac{-S/(m-1)}{B_m^{m-1}} \in K_k$ until the remaining denominator $B_1(\theta_k)$ is monic and squarefree.
2. **Engine 2 — Rothstein–Trager Resultant (`rothstein_trager`):**
   - Computes the degree-drop sign-corrected monic Sylvester resultant $R(c) = \operatorname{Res}_t(A_1(t) - c\,D(B_1(t)), B_1(t)) \in K_{k-1}[c]$.
   - Uses Bronstein's differential GCD $\gcd(S(c), D_c(S(c)))$ to isolate constant-root factors $S_{\text{const}}(c) \in C[c]$ ($D(c) = 0$) from non-constant factors ($D(c) \neq 0$, which emit `LiouvilleObstruction::NonConstantResultantRoot`).
   - Extracts constant logarithmic extensions across three algebraic levels **without mutating `TowerEnv`**:
     1. **Exact $\mathbb{Q}(i)$ Roots (`find_gauss_rat_root`):** Finds all Gaussian rational roots $c = \frac{a + b i}{m} \in \mathbb{Q}(i)$ via minimal integral scaling $w = m c \in \mathbb{Z}[i]$ and norm divisibility $(a^2 + b^2) \mid N(B_0)$.
     2. **Irreducible Quadratic Extensions (`QuadPoly` over $K_{k-1}(\sqrt{\Delta})[t]$):** Computes Galois-conjugate factors $G_\pm(t)$ and rational Galois traces $2\,\text{Re}_{\sqrt{\Delta}}(c_1 D(G_1)/G_1) \in K_k$.
     3. **Shifted Biquadratic & Ferrari Quartic Extensions (`ModCPoly` over $(K_{k-1}[c]/(S(c)))[t]$):** Applies Tschirnhaus shift $c = u - a_3/4$, tests exact Gaussian square roots, Sophie Germain splittings, and Ferrari's resolvent cubic $z^3 + 2pz^2 + (p^2 - 4q)z - \tilde{a}_1^2 = 0$, and handles irreducible shifted biquadratics $(c - r_0)^4 + p(c - r_0)^2 + q = 0$ via D5 quotient-field Lazard–Rioboo GCDs with exact Newton power-sum Galois traces ($4 w_0 + s_1 w_1 + s_2 w_2 + s_3 w_3 \in K_k$) and positive-radicand branch normalization (`branch_safe_const_sqrt`).
3. **Engine 3 — Logarithmic IBP & Risch–Norman RDE Quotient Projection:**
   - **Logarithmic Level (`integrate_log_level`, Bronstein Theorem 5.2.1):** For $P(\theta_k) = \sum_{j=0}^d p_j \theta_k^j$, recursively integrates $p_j$ ($j \ge 1$) and lifts $p_j = D(P_j) + c\,D(\theta_k)$ (`lift_antideriv_mod_outer_logs`, matching split complex logarithms against $\theta_k$), peeling $P_j \theta_k^j + \frac{c}{j+1}\theta_k^{j+1}$ and shifting $p_{j-1} \leftarrow p_{j-1} - j P_j D(\theta_k)$.
   - **Exponential Level & RDE Solver (`integrate_exp_level`, `solve_rde_quotient`):** Decouples $P(\theta_k) = \sum_{m \neq 0} p_m \theta_k^m + p_0$ into independent Risch Differential Equations $D(y_m) + m D(u_k) y_m = p_m$ in $K_{k-1}$. Constructs a bounded candidate rational denominator $Q$ (including normal poles of $p_m$ and $D(u_k)$ plus special exponential poles), builds the linear differential operator matrix $L(y) = D(y) + f_{\text{coeff}} y$ over a multi-variable monomial box, reduces $L$ to Reduced Row Echelon Form (RREF) over $C$, peels the exact solution $y_{\text{peeled}}$, and returns the unique RREF-reduced residual $r_m = p_m - L(y_{\text{peeled}})$ (emitting `LiouvilleObstruction::RdeNoSolution` when $r_m \neq 0$).

### Input & Output Examples

- **Integrable with Cancelling Non-Elementary Pieces:**
  - Input: `1/ln(x) - 1/ln(x)^2` $\implies f(\theta_1) = \frac{1}{\theta_1} - \frac{1}{\theta_1^2}$ in $K_1 = \mathbb{Q}(i)(x)(\theta_1)$, $\theta_1 = \ln x$.
  - Hermite Reduction peels $\frac{x}{\theta_1}$, shifting the simple-pole numerator from $\frac{1}{\theta_1}$ to $\frac{1}{\theta_1} - \frac{1}{\theta_1} = 0$.
  - Output: `integrable_part = x / log(x)`, `residual_rat = 0`, `obstructions = []`.
- **Provably Non-Integrable Mixed Expression:**
  - Input: `(2 - 2*x^2)*exp(-x^2)` $\implies f(\theta_1) = (2 - 2x^2)\theta_1$ with $\theta_1 = e^{-x^2}$.
  - RDE $y' - 2 x y = 2 - 2x^2$ projects onto $L(x) = (1 - 2x^2)$, peeling $y_{\text{peeled}} = x$ and leaving canonical residual $r_1 = 1$.
  - Output: `integrable_part = x * exp(-x^2)`, `residual_expr = exp(-x^2)`, `obstructions = [RdeNoSolution]`.

---

## Phase 5: Elementary Back-Simplification & Knuth DLX Minimal EML Synthesis

**Files:** [`src/elementary.rs`](../src/elementary.rs), [`src/dlx.rs`](../src/dlx.rs)

![Phase 5 Dual Output: Knuth DLX Exact-Cover Tiling and Elementary Recovery](../assets/dlx-exact-cover-tiling.svg)

### What Is Done

Produces **two complementary representations** of every computed antiderivative (and of every maximal integrable piece in the non-integrable case):

1. **Clean Standard Elementary Form (`antiderivative_expr`):** Converts complex exponential-logarithmic antiderivatives back into real textbook elementary functions (`Sin`, `Cos`, `ArcTan`, `ArcSin`, `Sqrt`, `Log`, `Exp`) renderable in both SymPy and Mathematica syntax.
2. **Minimum-Gate EML Tree / DAG (`antiderivative_eml`):** Uses **Knuth's Dancing Links (Algorithm X)** with branch-and-bound cost minimization to compile the antiderivative back into the smallest possible `{1, x, eml}` operator graph.

### Algorithms Used

1. **Elementary Back-Simplifier ([`src/elementary.rs`](../src/elementary.rs)):**
   - **Rational Radical Recovery:** Rewrites fractional powers $u^{1/2} \to \sqrt{u}$, $u^{-1/2} \to 1/\sqrt{u}$, and $(p/q)^{1/2} \to \sqrt{p}/\sqrt{q}$ (simplifying exact integer squares).
   - **Euler Complex Exponential Collapse:** Rewrites $\exp(i u) \to \cos(u) + i\sin(u)$ when $u$ is free of $i$, cancelling imaginary terms across conjugate exponential sums (e.g., $\int \sin^2 x\,dx \to \frac{1}{2}x - \frac{1}{4}\sin(2x)$).
   - **Inverse Sine & Lazard–Rioboo Conjugate-Log `ArcTan` Pairing:**
     - Matches $-i \ln(i u + \sqrt{1 - u^2}) \to \arcsin(u)$.
     - Pairs opposite-sign complex logarithms $c \ln(P) - c \ln(Q)$ in additive sums: when $P = A + i B$ and $Q = A - i B$ (with $A, B$ free of $i$) and $c = i k$, applies Lazard–Rioboo's identity $\ln\frac{A + i B}{A - i B} = 2 i \arctan(B / A)$ to emit $-2 k \arctan(B / A)$ (plus $\frac{1}{2}\ln(A^2 + B^2)$ when $c$ also has a real component $\alpha + i\beta$).
   - **Constant Integration-Offset Dropping (`to_elementary_antiderivative`):** Strips pure additive constants such as $-\frac{\pi}{2}$ or $i\pi$ introduced by log ratios so `1 / (x^2 + 1)` simplifies directly to `ArcTan[x]`.
2. **Knuth's Dancing Links Exact-Cover AST Tiler ([`src/dlx.rs`](../src/dlx.rs)):**
   - Applies strip-safe lowering (`lower_for_dlx`: bounded half-angle `ArcTan`, reciprocal `Sin`/`Cos`, constant zero-folding) and **reference-counted CSE DAG memoization** so repeated non-trivial subexpressions (common in algebraic substitutions) are DLX-tiled once and shared at 0 extra gate cost.
   - Uses `DlxSolver` at two levels:
     1. **Commutative `Add` Set-Partitioning (`pair_add_summands_dlx`):** Solves a weighted Exact Cover over $m$-term additive sums across all $m!$ permutations, pairing $+\exp(A)$ with $-\ln(B)$ into 1-gate `eml(A, B)` (and $e - \ln B$, $1 - \ln B$, $e - B$, $1 - B$) regardless of term order.
     2. **Compositional Operator-Tree Tiling:** Partitions arbitrarily large trees bottom-up into $\le 40$-operator chunks (with recursive DLX tiling on `Pow` bases/exponents and zero size bailouts), populates a **4-way toroidal doubly linked list (`DlxSolver`)** with 9 EML macro tiles (`EmlDirect` cost 1, `EMinusLn` cost 1, `OneMinusLn` cost 1, `ExpSingle` cost 1, `ExpDivEml` cost 2, `EMinus` cost 2, `OneMinus` cost 2, `LnSingle` cost 3, `SubGeneral` cost 5 with $e^2$-strip complex safety), and finds the minimum-cost cover via MRV column selection and branch-and-bound pruning.

### Input & Output Examples

- **DLX Tiling Optimality:**
  - `exp(x) - log(x)` $\longrightarrow$ **1 tile, 1 gate:** `eml(x, x)`
  - `exp(exp(x)) / x` $\longrightarrow$ **1 tile, 2 gates:** `eml(eml(x, x), 1)`
- **Elementary Back-Simplification:**
  - `1 / (x^2 + 1)` $\longrightarrow$ $-\frac{i}{2}\ln(x + i) + \frac{i}{2}\ln(x - i)$ $\longrightarrow$ **`ArcTan[x]`** (`atan(x)` in SymPy).
  - `Sin[x]^2` $\longrightarrow$ **`-1/4*Sin[2*x] + 1/2*x`**.

---

## Phase 6: Multi-Domain Verification & Concrete Pipeline Walkthroughs

**Files:** [`src/lib.rs`](../src/lib.rs), [`src/main.rs`](../src/main.rs)

### What Is Done

Every output returned by `integrate_expr` / `integrate_str` is numerically cross-checked before setting `verified: true`, ensuring zero silent algebraic regressions:

1. **Off-Axis Complex Decomposition Check (`verify_decomposition_numerically`):** Evaluates central finite differences $\frac{F(z + h) - F(z - h)}{2h} + r(z)$ ($h = 10^{-7}$) against $f(z)$ across four generic complex points $z \in \mathbb{C} \setminus \mathbb{R}$ (`1.37 + 0.23i`, `0.68 + 0.41i`, `1.89 - 0.31i`, `-0.53 + 0.77i`).
2. **Connected Real-Domain Interval Check (`verify_on_real_domain`):** For algebraic radical and inverse-trig antiderivatives, tests interior real points inside connected open domains — `(0.23, 0.53)` for $\sqrt{1 - 2x^2}$ / $\sqrt{1 - x^2}$ / `(0, pi/2)`, `(1.19, 1.43)` for $\sqrt{x^2 - 1}$ / `ArcSec[x]`, and `(2.13, 2.69)` for $\sqrt{x^2 - 2}$ — avoiding false branch-cut rejections across singular cusps such as $\sqrt{\cos^2 x} = \lvert \cos x \rvert$ at $x = \pi/2$.

---

### Complete Input $\to$ Output Examples Across All Three Outcomes

#### Outcome 1: `ELEMENTARY_INTEGRABLE` (Charlwood Benchmark `#5` — Pseudo-Elliptic Order-3 Torsion)

- **CLI Command:**
  ```bash
  cargo run --release -- "Cos[x]^2/Sqrt[Cos[x]^4 + Cos[x]^2 + 1]" --format mathematica
  ```
- **Phase Trace:**
  1. **Parser:** Parses Mathematica `InputForm` into `Div(Pow(Cos(x), 2), Sqrt(Add([Pow(Cos(x), 4), Pow(Cos(x), 2), 1])))`.
  2. **Phase 3A (`src/algebraic.rs`):** Substitutes $u = \tan x$ to obtain $\frac{1}{(1 + u^2)\sqrt{u^4 + 3u^2 + 3}}$, then applies order-3 pseudo-elliptic torsion $w = u\sqrt{u^4 + 3u^2 + 3}$ ($w^2 + 1 = (1 + u^2)^3$) to reduce to $\int \frac{dw}{3(w^2 + 1)}$.
  3. **Phase 4 (`src/risch.rs`):** Rothstein–Trager resultant over $\mathbb{Q}(i)$ finds residues $c = \pm \frac{i}{6}$ at $w = \mp i$, returning $\frac{i}{6}\ln(w + i) - \frac{i}{6}\ln(w - i)$.
  4. **Phase 5 (`src/elementary.rs` & `src/dlx.rs`):** Lazard–Rioboo back-simplifier collapses the conjugate logs into $\frac{1}{3}\arctan(w)$, and DLX synthesizes the EML DAG.
- **Output:**
  ```text
  Status             : ELEMENTARY_INTEGRABLE
  Antideriv (SymPy)  : 1/3*atan(sqrt(3 + 3*tan(x)**2 + tan(x)**4)*tan(x))
  Antideriv (MMA)    : 1/3*ArcTan[Sqrt[3 + 3*Tan[x]^2 + Tan[x]^4]*Tan[x]]
  Derivative Verified: true
  ```

#### Outcome 2: `NOT_ELEMENTARY_INTEGRABLE` (Exact Quotient Decomposition + Liouville Certificate)

- **CLI Command:**
  ```bash
  cargo run --release -- "(2 - 2*x**2)*exp(-x**2)" --format sympy
  ```
- **Output:**
  ```text
  Status             : NOT_ELEMENTARY_INTEGRABLE
  Simplified (SymPy) : 2*(1 - x**2)*exp(-x**2)
  Integrable Piece   : x*exp(-x**2)  (MMA: x*Exp[-x^2])
  Irreducible Kernel : ∫ (exp(-x**2)) dx  (MMA: Exp[-x^2])
  Liouville Proof #1 : Risch Differential Equation (D(y) + (-2*x)*y = 2 + -2*x**2) for exp(-x**2)^1
                       has no rational solution in the base field; reduces modulo exact derivatives
                       to canonical non-integrable kernel (1).
  Decomposition Check: true
  ```

#### Outcome 3: `DOMAIN_ERROR` (Malformed Raw $\ln(0)$ EML Tree at $k = 4$)

- **CLI Command:**
  ```bash
  cargo run --release -- "eml(1, eml(1, eml(eml(1, 1), 1)))" --format eml
  ```
- **Output:**
  ```text
  Status : DOMAIN_ERROR
  Detail : Malformed raw EML tree: right branch at DAG node #4 simplifies identically to 0 (ln(0) singularity)
  ```

---

## Verification Benchmark Summary

Run the full automated verification suite with `cargo test --release`:

| Test Suite | Coverage | Result |
| :--- | :--- | :--- |
| **[`tests/charlwood_problems.rs`](../tests/charlwood_problems.rs)** | All **50 / 50** problems from Kevin Charlwood's *Integration on Computer Algebra Systems* (2008): checks $F'_{\text{ours}}(x) = f(x)$, constant-difference agreement $F_{\text{ours}}(x) - F_{\text{Charlwood}}(x) = C$, and pure `{1, x, eml}` EML DAG derivative $F'_{\text{EML}}(z) = f(z)$ | **50 / 50 Passed (100%)** in ~6.3s |
| **[`tests/integration_suite.rs`](../tests/integration_suite.rs)** | Exhaustive $d \le 2$ census (all 38 trees), exhaustive $k = 3$ census (all 80 trees), $k = 4$ singularities (all 448 trees), all 15 Depth-5 Atlas benchmarks, SymPy/Mathematica & cancelling residuals, DLX tiling optimality, and elementary back-simplification | **6 / 6 Suites Passed (100%)** |
