# 3. EML Binary Trees (Leaves $\lbrace 1, x \rbrace$): Simplification, Resultant Dissolution, and Exact-Cover Analysis

This document explains what happens structurally when we view an EML expression as a uniform binary tree with leaves in $\lbrace 1, x \rbrace$, where every internal node branches into an **exponential left child** and a **negated logarithmic right child**:

$$
\operatorname{eml}(L, R) = +\exp(L) - \ln(R),
$$

and how to systematically:

1. **Simplify** the raw EML tree by collapsing hidden cancellations and dissolving nested exp-log chains into rational fractions;
2. **Decompose** the simplified function into **elementary integrable pieces** plus a **canonical irreducible non-integrable residual** (using Hermite reduction, the Rothstein–Trager resultant, and Risch Differential Equations); and
3. **Evaluate combinatorial Exact Cover / Knuth's Dancing Links (DLX)** versus continuous linear-algebraic decomposition (Risch–Norman), showing precisely where DLX fails on raw derivatives and where DLX excels in EML tree synthesis and sector partitioning.

---

## 3.1 Structural Anatomy of an EML Binary Tree with Leaves $\lbrace 1, x \rbrace$

Every syntactic expression in Odrzywołek's single-variable calculus is a full binary tree whose leaves are labeled solely by `1` or `x`:

```mermaid
flowchart TD
    Root["eml(L, R) = +exp(L) - ln(R)"]
    Root -- "+exp( . )" --> L["Left Subtree L"]
    Root -- "-ln( . )" --> R["Right Subtree R"]
    L --> L1["... -> Leaves in {1, x}"]
    R --> R1["... -> Leaves in {1, x}"]
```

### Three Fundamental Polarities of the Tree

1. **Asymmetric Edge Operators:**
   - Traversing a **left edge** applies $+\exp(\cdot)$: it *raises* transcendental exponential height unless its child begins with $\ln(\cdot)$, in which case $\exp(\ln u) = u$ **annihilates both operators** and turns exponent addition/subtraction into **multiplication/division**.
   - Traversing a **right edge** applies $-\ln(\cdot)$: it *lowers* exponential height whenever its child is an exponential ($\ln(\exp u) = u$), vanishes when its child is `1` ($\ln 1 = 0$), and blows up if its child simplifies to `0` ($\ln 0 = -\infty$).
2. **Every Node Is Simultaneously an Additive Split:**
   Because $\operatorname{eml}(L, R) = \exp(L) - \ln(R)$ and integration is linear, any **spine** of right-nested or left-cancelled `eml` nodes represents a linear combination of terms.
3. **Two Leaf Regimes (`1`-Pure vs. `x`-Active):**
   - Any subtree whose leaves are all `1` evaluates to an **EML constant** $c \in \mathcal{C}_{\text{EML}}$ ($D(c) = 0$).
   - A subtree containing `x` leaves is *usually* variable-dependent, **except** when an algebraic identity annihilates `x` (first occurring at depth 3, $k = 3$: $\operatorname{eml}(x, \operatorname{eml}(\operatorname{eml}(x, 1), 1)) = e^x - \ln(e^{e^x}) \equiv 0$).

---

## 3.2 Stage 1: Bottom-Up Tree Simplification & Exp-Log Dissolution

A raw EML tree hides elementary algebra (addition, subtraction, multiplication, division, powers) inside deeply nested $\exp$ and $\ln$ wrappers. Attempting to integrate a raw EML tree directly without algebraic dissolution fails immediately even on Depth-2 trees such as `eml(eml(1, x), 1)`.

Instead, we apply a **7-Rule Bottom-Up Rewrite System** from the leaves `{1, x}` upward into an intermediate **Linear-Exp-Log-Rational DAG**:

### The 7 Canonical EML Rewrite Rules

| Rule | Pattern in EML / Intermediate AST | Rewritten Form | Mathematical Justification & Impact |
| :--- | :--- | :--- | :--- |
| **R1 (Right-One)** | $\operatorname{eml}(A, 1)$ | $\exp(A)$ | $\ln(1) = 0$. Eliminates dummy right leaf. |
| **R2 (Zero-Id)** | $\operatorname{eml}(A, \operatorname{eml}(\operatorname{eml}(A, 1), 1))$ | $0$ | $e^A - \ln(\exp(e^A)) = 0$. Collapses arbitrary-variable hidden zeros. |
| **R3 (Universal Log)** | $\operatorname{eml}(A, \operatorname{eml}(\operatorname{eml}(A, B), 1))$ | $\ln(B)$ | $e^A - \ln(\exp(e^A - \ln B)) = \ln B$ (for arbitrary $A$, not just $A=1$). |
| **R4 (Direct Inverses)** | $\exp(\ln B)$ and $\ln(\exp A)$ | $B$ ($B \neq 0$) and $A$ | Cancels back-to-back left-right inverse wrappers on the local analytic domain. |
| **R5 (Linear Merge)** | $\operatorname{eml}(\ln A, \exp B)$ and $\operatorname{eml}(0, \exp B)$ | $A - B$ and $1 - B$ | Extracts flat $C$-linear combinations $\sum c_i t_i$. |
| **R6 (Multiplicative Dissolution)** | $\exp\left(c + \sum_i \alpha_i + \sum_j q_j \ln(\beta_j)\right)$ | $e^c \left(\prod_j \beta_j^{q_j}\right) \prod_i \exp(\alpha_i)$ | **Crucial step:** Converts linear combinations of logs inside an exponential into **rational products, quotients, and powers**. |
| **R7 (Singularity Trap)** | $\ln(0)$ (i.e. $\operatorname{eml}(A, R)$ with $R \equiv 0$) | `DOMAIN_ERROR` | Detects malformed trees before integration. |

### Why Rule R6 ("Multiplicative Dissolution") Is Indispensable

Consider the two depth-2 trees `eml(eml(1, x), 1)` and `eml(eml(x, x), 1)`:

- **Before R6:** `eml(eml(1, x), 1)` looks like $\exp(e - \ln x)$, a height-2 composition of $\exp$ over $\ln$.
- **After R6:** $\exp(e - \ln x) \longrightarrow e^e \cdot x^{-1} = \dfrac{e^e}{x} \in C(x)$. All exponential and logarithmic operators **dissolve completely**, leaving a pure rational function of $x$ whose antiderivative is immediately $e^e \ln x$.
- Similarly, `eml(eml(x, x), 1)` $= \exp(e^x - \ln x) \longrightarrow \dfrac{e^{e^x}}{x}$, cleanly separating the rational denominator $\frac{1}{x}$ from the tower exponential $\theta_2 = e^{e^x}$.

---

## 3.3 Stage 2: Why You Cannot Simply Integrate Tree Branches Independently

Because $\operatorname{eml}(L, R) = \exp(L) - \ln(R)$, it is tempting to try a naive recursive rule:

> *Naive Attempt:* "Simplify the tree into a sum $f = \sum_{k=1}^M s_k$, test whether each piece $s_k$ is integrable, and collect the non-integrable $s_k$'s."

**This naive strategy is mathematically unsound** in one direction:

- If every $s_k$ *is* elementary integrable, then $f = \sum s_k$ is certainly elementary integrable ($F = \sum F_k$).
- **HOWEVER**, $f = s_1 + s_2$ **can be elementary integrable even when NEITHER $s_1$ NOR $s_2$ is elementary integrable.**

### Two Classic Counterexamples to Independent Branch Integration

1. **Cancelling Logarithmic Residuals:**

$$
f(x) = \underbrace{\frac{1}{\ln x}}_{\text{not integrable}} - \underbrace{\frac{1}{(\ln x)^2}}_{\text{not integrable}}.
$$

Integrating the second term by parts yields $-\int \frac{dx}{(\ln x)^2} = \frac{x}{\ln x} - \int \frac{dx}{\ln x}$. Its irreducible non-integrable part ($-\int \frac{dx}{\ln x}$) **exactly cancels** the first term ($+\int \frac{dx}{\ln x}$), leaving an exact elementary derivative:

$$
\int \left(\frac{1}{\ln x} - \frac{1}{(\ln x)^2}\right) dx = \frac{x}{\ln x} + C.
$$

2. **Cancelling Super-Exponential Residuals:**

$$
f(x) = \underbrace{e^{e^x}}_{\text{not integrable}} + \underbrace{x \, e^x \, e^{e^x}}_{\text{not integrable}} = D\left(x \, e^{e^x}\right) \implies \int f(x)\,dx = x \, e^{e^x} + C.
$$

### The True Algebraic Solution: Canonical Quotient Decomposition $K / D(K)$

In differential algebra, $D : K \to K$ is a $C$-**linear map**, and Liouville's operator $(v_0, u_1, \dots, u_m) \mapsto D(v_0) + \sum c_i \frac{D(u_i)}{u_i}$ has image $\mathcal{I}_{\text{elem}}(K) \subseteq K$, which is a $C$-**linear subspace** of $K$.

Therefore, "dissolving an EML tree into integrable pieces and irreducible unintegrable parts" means computing a **canonical projection operator** $\Pi : K \to K$ onto a direct-sum complement $\mathcal{R}$ of $\mathcal{I}_{\text{elem}}(K)$:

$$
K = \mathcal{I}_{\text{elem}}(K) \oplus \mathcal{R}, \qquad f = \underbrace{D(F_{\text{elem}})}_{\in \mathcal{I}_{\text{elem}}(K)} + \underbrace{\Pi(f)}_{\in \mathcal{R}},
$$

with the **uniqueness guarantee**:

$$
\Pi(s_1 + s_2) = \Pi(s_1) + \Pi(s_2), \qquad \text{and} \qquad f \text{ is elementary integrable} \iff \Pi(f) = 0.
$$

With a canonical projection $\Pi$:

- In $\frac{1}{\ln x} - \frac{1}{(\ln x)^2}$, $\Pi\left(\frac{1}{\ln x}\right) = \frac{1}{\ln x}$ and $\Pi\left(-\frac{1}{(\ln x)^2}\right) = -\frac{1}{\ln x}$ (with integrable peel $D(x/\ln x)$), so their residuals sum to $\frac{1}{\ln x} - \frac{1}{\ln x} = 0$.
- In `eml(eml(x, 1), x)` $= e^{e^x} - \ln x$, $\Pi(-\ln x) = 0$ (integrable peel $D(x - x\ln x)$) and $\Pi(e^{e^x}) = e^{e^x} \neq 0$, giving the exact decomposition:

$$
\int \operatorname{eml}(\operatorname{eml}(x, 1), x)\,dx = \underbrace{(x - x\ln x)}_{\text{integrable piece}} + \underbrace{\int e^{e^x}\,dx}_{\text{irreducible residual}}.
$$

---

## 3.4 Stage 3: The Three Algebraic Engines That Dissolve $f \in K_n$ (Hermite, Resultant, RDE)

Once Stage 1 rewrites $T_f$ and Risch's Structure Theorem ([Document 2, Theorem 2.4](02-decidability-and-zero-equivalence.md#theorem-24-rischs-structure-theorem-1975--axs-differential-schanuel-theorem-1971)) orders the algebraically independent generators into a regular tower

$$
K_0 = C(x), \quad K_1 = K_0(\theta_1), \quad \dots, \quad K_n = K_{n-1}(\theta_n),
$$

we view $f \in K_{n-1}(\theta_n)$ as a univariate rational function $f(\theta_n) = P(\theta_n) + \frac{A(\theta_n)}{B(\theta_n)}$ ($\deg A < \deg B$, $\gcd(A, B) = 1$) over the coefficient field $F = K_{n-1}$. Three classical polynomial/resultant algorithms then dissolve $f$ completely:

### Engine 1: Hermite Reduction (Dissolving All Multiple Poles Without Roots)

Compute the squarefree factorization $B = B_1 B_2^2 \cdots B_m^m$ over $F[\theta_n]$. While $m \ge 2$:

- Since $B_m$ is squarefree and coprime to $U = B / B_m^m$ (after factoring any $\theta_n^k$ out into the Laurent polynomial $P$ when $\theta_n$ is exponential), $\gcd(U\,D(B_m), B_m) = 1$ in $F[\theta_n]$.
- Use the Extended Euclidean Algorithm to find $S, T \in F[\theta_n]$ solving $S \cdot (U\,D(B_m)) + T \cdot B_m = A$.
- Integration by parts peels off an **exact rational antiderivative piece** $\frac{-S/(m-1)}{B_m^{m-1}} \in K_n$ and reduces the denominator multiplicity from $m$ to $m - 1$.

At the end of Hermite Reduction:

$$
f = D(v_{\text{Hermite}}) + P(\theta_n) + \frac{A_1(\theta_n)}{B_1(\theta_n)},
$$

where $B_1(\theta_n)$ is **squarefree** (only simple poles remain).

### Engine 2: The Rothstein–Trager Resultant (Dissolving Simple Poles into Logarithms vs. Irreducible Kernel)

To test whether the remaining simple-pole fraction $\frac{A_1(\theta_n)}{B_1(\theta_n)}$ ($\deg A_1 < \deg B_1$, $B_1$ monic squarefree, $\gcd(A_1, B_1) = 1$) integrates to a sum of logarithms $\sum c_i \ln u_i$, we introduce a new indeterminate $c$ and compute the **Rothstein–Trager Resultant**:

$$
R(c) = \operatorname{Res}_{\theta_n}\Big(A_1(\theta_n) - c \cdot D\big(B_1(\theta_n)\big),\;\; B_1(\theta_n)\Big) \in F[c].
$$

(When $\theta_n = \exp(u_n)$, guarantee $\theta_n \nmid B_1(\theta_n)$ first by moving $\theta_n = 0$ poles into the Laurent polynomial $P(\theta_n)$.)

**Theorem 3.1 (Rothstein 1976; Trager 1976; Lazard–Rioboo 1990; Bronstein 2005):**

1. Separate the squarefree factors of $R(c)$ into constant factors $S_{\text{const}}(c) \in C[c]$ (via Bronstein's differential GCD $\gcd(S, D_c(S))$ when coefficients lie in $F$) and non-constant factors.
2. **Constant-Root Split:**
   - **Constant roots ($D(c_i) = 0$, i.e. $c_i \in \overline{C}$):** For each constant root $c_i$, set:

$$
G_i(\theta_n) = \gcd_{F(c_i)[\theta_n]}\Big(A_1(\theta_n) - c_i\,D(B_1(\theta_n)),\;\; B_1(\theta_n)\Big).
$$

   Then $c_i \frac{D(G_i)}{G_i}$ is **100% elementary integrable**, contributing $+c_i \ln G_i(\theta_n)$ (encoded in EML as $c_i \cdot \operatorname{LN}(G_i)$).
   - **Non-constant roots ($D(c_i) \neq 0$, i.e. $c_i \in \overline{F} \setminus \overline{C}$):** By Liouville's Theorem, the corresponding factor $B_{\text{bad}}(\theta_n) \mid B_1(\theta_n)$ has **provably NO elementary integral**. Subtracting the Galois trace of the constant-root logarithmic derivatives cleanly isolates the **irreducible non-integrable fractional residual** $\frac{A_{\text{bad}}(\theta_n)}{B_{\text{bad}}(\theta_n)}$.

> **Concrete Example of the Resultant Catching Non-Integrability:**
> Take $f(x) = \frac{1}{\ln x} = \frac{1}{\theta_1}$ in $K_1 = \mathbb{C}(x)(\theta_1)$ where $\theta_1 = \ln x$ and $D(\theta_1) = \frac{1}{x}$. Here $A_1(\theta_1) = 1$ and $B_1(\theta_1) = \theta_1$, so $D(B_1) = \frac{1}{x}$. The Rothstein–Trager resultant is $R(c) = \operatorname{Res}_{\theta_1}(1 - c / x, \theta_1) = 1 - c / x = 0 \implies c = x$. Because $D(c) = D(x) = 1 \neq 0$, $c = x$ is **not a constant**, so $\frac{1}{\ln x}$ is **immediately proved non-integrable** in one resultant evaluation.

### Engine 3: Polynomial / Laurent Part ($P(\theta_n)$) & Risch Differential Equation

- **Case A ($\theta_n = \ln u_n$ is logarithmic):** $P(\theta_n) = \sum_{j=0}^d p_j \theta_n^j$ ($p_j \in K_{n-1}$) is reduced top-down from degree $d$ to $0$. By Bronstein Theorem 5.2.1, $p_j \theta_n^j$ ($j \ge 1$) is integrable iff $p_j = D(P_j) + c \, D(\theta_n)$ for $P_j \in K_{n-1}$ and constant $c \in C$, peeling $P_j \theta_n^j + \frac{c}{j+1}\theta_n^{j+1}$. Any step that fails leaves a unique minimal-degree logarithmic residual.
- **Case B ($\theta_n = \exp u_n$ is exponential):** $P(\theta_n) = \sum_{k=-M}^{N} p_k \theta_n^k$ is a Laurent polynomial. Because $D(y_k \theta_n^k) = (D(y_k) + k\,D(u_n)\,y_k)\theta_n^k$, **distinct modes $k \in \mathbb{Z}$ NEVER interact**:
  - Mode $k = 0$: $p_0 \in K_{n-1}$ recurses one level down the tower ($K_{n-1}$).
  - Each mode $k \neq 0$: decouples into an independent **Risch Differential Equation (RDE)** in $K_{n-1}$:

$$
D(y_k) + k\,D(u_n)\,y_k = p_k, \qquad y_k \in K_{n-1}.
$$

  If solved, $p_k \theta_n^k = D(y_k \theta_n^k)$ is **elementary integrable**. If unsolvable, reducing $p_k$ modulo the image of $y \mapsto D(y) + k D(u_n) y$ yields a **unique minimal-degree canonical residual** $r_k \theta_n^k$ (such as $\frac{1}{x}e^x$, $1 \cdot e^{e^x}$, or $1 \cdot e^{-x^2}$).

---

## 3.5 Dancing Links (Exact Cover / DLX) vs. Risch–Norman Linear Decomposition

Let us compare **Donald Knuth's Dancing Links (DLX / Algorithm X for Exact Cover)** against continuous linear-algebraic decomposition (Risch–Norman) so we use DLX **where it genuinely gives an exact combinatorial optimum** and linear algebra / resultants **where Boolean 0-1 cover cannot apply**.

### 3.5.1 Why Raw Derivative Matching Is Linear Algebra, Not 0-1 Exact Cover

In Knuth's **Exact Cover** problem, we are given a binary matrix $M \in \lbrace 0, 1 \rbrace^{R \times N}$ (rows = candidate pieces, columns = target elements) and look for a subset of rows $S \subseteq \lbrace 1, \dots, R \rbrace$ with weights $w_r \in \lbrace 0, 1 \rbrace$ such that:

$$
\sum_{r=1}^{R} w_r M_{r, c} = 1 \quad \forall c \in \lbrace 1, \dots, N \rbrace, \qquad w_r \in \lbrace 0, 1 \rbrace.
$$

Compare this against expressing an integrand $f = \sum_{c=1}^N b_c m_c$ (a linear combination of transcendental monomials $m_c$) as a sum of derivatives of candidate basis terms $\lbrace g_1, \dots, g_R \rbrace$:

$$
\sum_{r=1}^{R} \alpha_r \, \big[D(g_r)\big]_c = b_c \quad \forall c \in \lbrace 1, \dots, N \rbrace, \qquad \alpha_r \in C.
$$

Three mismatches occur if you try to solve $\sum \alpha_r D(g_r) = f$ with 0-1 Exact Cover:

1. **Non-binary & Fractional / Transcendental Weights:** Even $\int x\,dx = \frac{1}{2}x^2$ requires weight $\alpha_r = \frac{1}{2} \notin \lbrace 0, 1 \rbrace$, and $\int \operatorname{eml}(\operatorname{eml}(1, x), 1)\,dx = e^e \ln x$ requires $\alpha_r = e^e \in \mathcal{C}_{\text{EML}}$.
2. **Signed Cancellation ("Overlapping Rows"):** Consider $f(x) = x^2 e^x$. Its integral is $(x^2 - 2x + 2)e^x$, where $D(x^2 e^x) = x^2 e^x + 2x e^x$, $D(x e^x) = x e^x + e^x$, and $D(e^x) = e^x$. Columns $x e^x$ and $e^x$ have target $b_c = 0$ in $f(x)$ and are hit **multiple times with opposite signs** ($+2 - 2 = 0$ and $-2 + 2 = 0$). In 0-1 Exact Cover, overlapping columns are forbidden instead of cancelling.
3. **Polynomial Complexity via Gaussian Elimination:** Solving $M^\top \boldsymbol{\alpha} = \mathbf{b}$ over a field $C$ takes **polynomial time** $O(\min(R, N)^3)$ via Gaussian elimination (the **Risch–Norman Algorithm**), whereas 0-1 Exact Cover is NP-complete.

### 3.5.2 Where Dancing Links (DLX) Excels in `eml-integrator`: Minimum-Gate EML AST Tiling

Once the antiderivative $F(x)$ is computed in algebraic/elementary form, we compile $F(x)$ **back into an EML binary tree/DAG** $T_F$ using as few `eml` gates as possible:

- Naive macro substitution (`+`, `-`, `*`, `/`, `exp`, `ln` expanded in isolation) produces bloated EML trees with redundant $\exp/\ln$ wrappers.
- Instead, `src/dlx.rs` defines a library of **compound EML macro tiles**, each covering 1 to 4 AST operator nodes in 1 to 5 `eml` gates:
  - **Tile `EmlDirect` (cost 1):** `eml(A, B)` covers $\exp(A) - \ln(B)$ (**3 AST nodes** covered by **1 EML gate**).
  - **Tile `ExpDivEml` (cost 2):** `eml(eml(A, B), 1)` covers $\exp(\exp(A)) / B$ (**4 AST nodes** covered by **2 EML gates**).
  - **Tile `EMinusLn` (cost 1):** `eml(1, B)` covers $e - \ln(B)$.
  - **Tile `OneMinusLn` (cost 1):** `eml(0, B)` covers $1 - \ln(B)$.
  - **Tile `EMinus` (cost 2):** `eml(1, eml(B, 1))` covers $e - B$.
  - **Tile `OneMinus` (cost 2):** `eml(0, eml(B, 1))` covers $1 - B$.
  - **Tile `ExpSingle` (cost 1):** `eml(A, 1)` covers $\exp(A)$.
  - **Tile `LnSingle` (cost 3):** `eml(1, eml(eml(1, B), 1))` covers $\ln(B)$.
  - **Tile `SubGeneral` (cost 5):** `eml(ln(A), exp(B))` covers $A - B$.
- **Exact Cover Formulation Solved by DLX (`DlxSolver` in `src/dlx.rs`):**
  - **Primary Columns:** Every internal operator node $v \in V_{\text{op}}(\text{AST}(F))$ of the lowered antiderivative AST.
  - **Candidate Rows:** Every valid placement of an EML macro tile rooted at node $v$ matching the local AST pattern.
  - **Objective:** Cover every internal AST operator node **exactly once** while minimizing total `eml` gate cost $\sum \operatorname{cost}(r)$ via Knuth's Dancing Links with branch-and-bound pruning.

---

## 3.6 End-to-End Dissolution Flowchart

```mermaid
flowchart TD
    In["Input Expression (Mathematica / SymPy / EML)"] --> S1["Phase 1 & 2: Hash-Consed EML DAG + 7-Rule Simplifier<br/>R1-R5: Cancel exp/ln & hidden zeros<br/>R6: Dissolve exp(a - ln b) -> e^a / b<br/>R7: Trap ln(0) Domain Errors"]
    S1 -- "ln(0) detected" --> Err["Output: DOMAIN_ERROR"]
    S1 -- "Valid expression" --> S2["Phase 3: Algebraic Rationalizer & Risch Tower Builder<br/>Rationalize radicals / trig / IBP<br/>Risch Structure Theorem -> K = C(x)(theta_1, ..., theta_n)"]
    S2 --> S3["Phase 4: Recursive Quotient Dissolution K = I_elem(K) + R<br/>Hermite Reduction + Rothstein-Trager Resultant + RDE"]
    S3 --> Check{"Canonical Residual r_irred == 0 ?"}
    Check -- "Yes" --> DLX["Phase 5 & 6: Elementary Back-Simplifier + DLX Minimal EML Tiler<br/>Recover Sin/Cos/ArcTan/Sqrt + Verify Derivative"]
    DLX --> OutYes["Output: ELEMENTARY_INTEGRABLE<br/>Antiderivative Expr + Minimal EML DAG"]
    Check -- "No" --> OutNo["Output: NOT_ELEMENTARY_INTEGRABLE<br/>Integrable Piece + Irreducible Kernel + Liouville Proof"]
```
