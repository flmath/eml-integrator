# 3. EML Binary Trees (Leaves $\{1, x\}$): Simplification, Resultant Dissolution, and Exact-Cover Analysis

This document explains what happens structurally when we view an EML expression as a uniform binary tree with leaves in $\{1, x\}$, where every internal node branches into an **exponential left child** and a **negated logarithmic right child**:

$$\operatorname{eml}(L, R) = +\exp(L) - \ln(R),$$

and how to systematically:
1. **Simplify** the raw EML tree by collapsing hidden cancellations and dissolving nested exp-log chains into rational fractions;
2. **Decompose** the simplified function into **elementary integrable pieces** plus a **canonical irreducible non-integrable residual** (using Hermite reduction, the Rothstein–Trager resultant, and Risch Differential Equations); and
3. **Evaluate combinatorial Exact Cover / Knuth's Dancing Links (DLX)** versus continuous linear-algebraic decomposition (Risch–Norman), showing precisely where DLX fails on raw derivatives and where DLX excels in EML tree synthesis and sector partitioning.

---

## 3.1 Structural Anatomy of an EML Binary Tree with Leaves $\{1, x\}$

Every syntactic expression in Odrzywołek's single-variable calculus is a full binary tree whose leaves are labeled solely by `1` or `x`:

```mermaid
flowchart TD
    Root["eml(L, R) = +exp(L) − ln(R)"]
    Root -- "+exp( · )" --> L["Left Subtree L"]
    Root -- "−ln( · )" --> R["Right Subtree R"]
    L --> L1["... → Leaves in {1, x}"]
    R --> R1["... → Leaves in {1, x}"]
```

### Three Fundamental Polarities of the Tree
1. **Asymmetric Edge Operators:**
   - Traversing a **left edge** applies $+\exp(\cdot)$: it *raises* transcendental exponential height unless its child begins with $\ln(\cdot)$, in which case $\exp(\ln u) = u$ **annihilates both operators** and turns exponent addition/subtraction into **multiplication/division**!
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
| **R2 (Zero-Id)** | $\operatorname{eml}(A, \operatorname{eml}(\operatorname{eml}(A, 1), 1))$ | $0$ | $e^A - \ln(\exp(e^A)) = 0$. Collapses arbitrary-variable hidden zeros! |
| **R3 (Universal Log)** | $\operatorname{eml}(A, \operatorname{eml}(\operatorname{eml}(A, B), 1))$ | $\ln(B)$ | $e^A - \ln(\exp(e^A - \ln B)) = \ln B$ (for arbitrary $A$, not just $A=1$!). |
| **R4 (Direct Inverses)** | $\exp(\ln B)$ and $\ln(\exp A)$ | $B$ ($B \neq 0$) and $A$ | Cancels back-to-back left-right inverse wrappers on the local analytic domain. |
| **R5 (Linear Merge)** | $\operatorname{eml}(\ln A, \exp B)$ and $\operatorname{eml}(0, \exp B)$ | $A - B$ and $1 - B$ | Extracts flat $C$-linear combinations $\sum c_i t_i$. |
| **R6 (Multiplicative Dissolution)** | $\exp\!\left(c + \sum_i \alpha_i + \sum_j q_j \ln(\beta_j)\right)$ | $e^c \left(\prod_j \beta_j^{q_j}\right) \prod_i \exp(\alpha_i)$ | **Crucial step:** Converts linear combinations of logs inside an exponential into **rational products, quotients, and powers**! |
| **R7 (Singularity Trap)** | $\ln(0)$ (i.e. $\operatorname{eml}(A, R)$ with $R \equiv 0$) | `DOMAIN_ERROR` | Detects malformed trees before integration. |

### Why Rule R6 ("Multiplicative Dissolution") Is Indispensable
Consider the two depth-2 trees `eml(eml(1, x), 1)` and `eml(eml(x, x), 1)`:
- **Before R6:** `eml(eml(1, x), 1)` looks like $\exp(e - \ln x)$, a height-2 composition of $\exp$ over $\ln$.
- **After R6:** $\exp(e - \ln x) \longrightarrow e^e \cdot x^{-1} = \dfrac{e^e}{x} \in C(x)$! All exponential and logarithmic operators **dissolve completely**, leaving a pure rational function of $x$ whose antiderivative is immediately $e^e \ln x$.
- Similarly, `eml(eml(x, x), 1)` $= \exp(e^x - \ln x) \longrightarrow \dfrac{e^{e^x}}{x}$, cleanly separating the rational denominator $\frac{1}{x}$ from the tower exponential $\theta_2 = e^{e^x}$.

---

## 3.3 Stage 2: Why You Cannot Simply Integrate Tree Branches Independently

Because $\operatorname{eml}(L, R) = \exp(L) - \ln(R)$, it is tempting to try a naive recursive rule:
> *Naive Attempt:* "Simplify the tree into a sum $f = \sum_{k=1}^M s_k$, test whether each piece $s_k$ is integrable, and collect the non-integrable $s_k$'s."

**This naive strategy is mathematically unsound** in one direction:
- If every $s_k$ *is* elementary integrable, then $f = \sum s_k$ is certainly elementary integrable ($F = \sum F_k$).
- **HOWEVER**, $f = s_1 + s_2$ **can be elementary integrable even when NEITHER $s_1$ NOR $s_2$ is elementary integrable!**

### Two Classic Counterexamples to Independent Branch Integration
1. **Cancelling Logarithmic Residuals:**
   $$f(x) = \underbrace{\frac{1}{\ln x}}_{\text{not integrable }(\operatorname{li}(x))} - \underbrace{\frac{1}{(\ln x)^2}}_{\text{not integrable}}.$$
   Integrating the second term by parts yields $-\int \frac{dx}{(\ln x)^2} = \frac{x}{\ln x} - \int \frac{dx}{\ln x}$. Notice that its irreducible non-integrable part ($-\int \frac{dx}{\ln x}$) **exactly cancels** the first term ($+\int \frac{dx}{\ln x}$), leaving an exact elementary derivative:
   $$\int \left(\frac{1}{\ln x} - \frac{1}{(\ln x)^2}\right) dx = \frac{x}{\ln x} + C!$$

2. **Cancelling Super-Exponential Residuals:**
   $$f(x) = \underbrace{e^{e^x}}_{\text{not integrable}} + \underbrace{x \, e^x \, e^{e^x}}_{\text{not integrable}} = D\!\left(x \, e^{e^x}\right) \implies \int f(x)\,dx = x \, e^{e^x} + C!$$

### The True Algebraic Solution: Canonical Quotient Decomposition $K / D(K)$
In differential algebra, $D : K \to K$ is a **$C$-linear map** (or more generally, Liouville's operator $(v_0, u_1, \dots, u_m) \mapsto D(v_0) + \sum c_i \frac{D(u_i)}{u_i}$ maps into $K$ whose image $\mathcal{I}_{\text{elem}}(K) \subseteq K$ is a **$C$-linear subspace** of $K$!).

Therefore, "dissolving an EML tree into integrable pieces and irreducible unintegrable parts" means computing a **canonical projection operator** $\Pi : K \to K$ onto a direct-sum complement $\mathcal{R}$ of $\mathcal{I}_{\text{elem}}(K)$:

$$K = \mathcal{I}_{\text{elem}}(K) \oplus \mathcal{R}, \qquad f = \underbrace{D(F_{\text{elem}})}_{\in \mathcal{I}_{\text{elem}}(K)} + \underbrace{\Pi(f)}_{\in \mathcal{R}},$$

with the **uniqueness guarantee**:

$$\Pi(s_1 + s_2) = \Pi(s_1) + \Pi(s_2), \qquad \text{and} \qquad f \text{ is elementary integrable} \iff \Pi(f) = 0!$$

With a canonical projection $\Pi$:
- In $\frac{1}{\ln x} - \frac{1}{(\ln x)^2}$, $\Pi\!\left(\frac{1}{\ln x}\right) = \frac{1}{\ln x}$ and $\Pi\!\left(-\frac{1}{(\ln x)^2}\right) = -\frac{1}{\ln x}$ (with integrable peel $D(x/\ln x)$), so their residuals sum to $\frac{1}{\ln x} - \frac{1}{\ln x} = 0$!
- In `eml(eml(x, 1), x)` $= e^{e^x} - \ln x$, $\Pi(-\ln x) = 0$ (integrable peel $D(x - x\ln x)$) and $\Pi(e^{e^x}) = e^{e^x} \neq 0$, giving the exact decomposition:
  $$\int \operatorname{eml}(\operatorname{eml}(x, 1), x)\,dx = \underbrace{(x - x\ln x)}_{\text{integrable piece}} + \underbrace{\int e^{e^x}\,dx}_{\text{irreducible residual}}.$$

---

## 3.4 Stage 3: The Three Algebraic Engines That Dissolve $f \in K_n$ (Hermite, Resultant, RDE)

Once Stage 1 rewrites $T_f$ and Risch's Structure Theorem (Document 2, Theorem 2.4) orders the algebraically independent generators into a regular tower

$$K_0 = C(x), \quad K_1 = K_0(\theta_1), \quad \dots, \quad K_n = K_{n-1}(\theta_n),$$

we view $f \in K_{n-1}(\theta_n)$ as a univariate rational function $f(\theta_n) = P(\theta_n) + \frac{A(\theta_n)}{B(\theta_n)}$ ($\deg A < \deg B$, $\gcd(A, B) = 1$) over the coefficient field $F = K_{n-1}$. Three classical polynomial/resultant algorithms then dissolve $f$ completely:

### Engine 1: Hermite Reduction (Dissolving All Multiple Poles Without Roots)
Compute the squarefree factorization $B = B_1 B_2^2 \cdots B_m^m$ over $F[\theta_n]$. While $m \ge 2$:
- Since $B_m$ is squarefree and coprime to $U = B / B_m^m$ (after factoring any $\theta_n^k$ out into the Laurent polynomial $P$ when $\theta_n$ is exponential), $\gcd(U\,D(B_m), B_m) = 1$ in $F[\theta_n]$.
- Use the Extended Euclidean Algorithm to find $S, T \in F[\theta_n]$ solving $S \cdot (U\,D(B_m)) + T \cdot B_m = A$.
- Integration by parts peels off an **exact rational antiderivative piece** $\frac{-S/(m-1)}{B_m^{m-1}} \in K_n$ and reduces the denominator multiplicity from $m$ to $m - 1$!

At the end of Hermite Reduction:
$$f = D(v_{\text{Hermite}}) + P(\theta_n) + \frac{A_1(\theta_n)}{B_1(\theta_n)},$$
where $B_1(\theta_n)$ is **squarefree** (only simple poles remain!).

### Engine 2: The Rothstein–Trager Resultant (Dissolving Simple Poles into Logarithms vs. Irreducible Kernel)
To test whether the remaining simple-pole fraction $\frac{A_1(\theta_n)}{B_1(\theta_n)}$ ($\deg A_1 < \deg B_1$, $B_1$ monic squarefree, $\gcd(A_1, B_1) = 1$) integrates to a sum of logarithms $\sum c_i \ln u_i$, we introduce a new indeterminate $c$ and compute the **Rothstein–Trager Resultant**:

$$R(c) = \operatorname{Res}_{\theta_n}\!\Big(A_1(\theta_n) - c \cdot D\big(B_1(\theta_n)\big),\;\; B_1(\theta_n)\Big) \in F[c].$$

**(When $\theta_n = \exp(u_n)$, guarantee $\theta_n \nmid B_1(\theta_n)$ first by moving $\theta_n = 0$ poles into the Laurent polynomial $P(\theta_n)$.)**

**Theorem 3.1 (Rothstein 1976; Trager 1976; Lazard–Rioboo 1990):**
1. Factor $R(c)$ over $F$: every root $c_i$ of $R(c) = 0$ is a residue of $\frac{A_1}{B_1}$ in Liouville's formula.
2. **Constant-Root Split:** Separate the factors of $R(c)$ into:
   - **Constant roots ($D(c_i) = 0$, i.e. $c_i \in \overline{C}$):** For each constant root $c_i$, set
     $$G_i(\theta_n) = \gcd_{F(c_i)[\theta_n]}\!\Big(A_1(\theta_n) - c_i\,D(B_1(\theta_n)),\;\; B_1(\theta_n)\Big).$$
     Then $c_i \frac{D(G_i)}{G_i}$ is **100% elementary integrable**, contributing $+c_i \ln G_i(\theta_n)$ (encoded in EML as $c_i \cdot \operatorname{LN}(G_i)$)!
   - **Non-constant roots ($D(c_i) \neq 0$, i.e. $c_i \in \overline{F} \setminus \overline{C}$):** By Liouville's Theorem, the corresponding factor $B_{\text{bad}}(\theta_n) \mid B_1(\theta_n)$ has **provably NO elementary integral**! Partial-fraction splitting $B_1 = B_{\text{good}} \cdot B_{\text{bad}}$ cleanly separates the integrable logarithmic part from the **irreducible non-integrable fractional residual** $\frac{A_{\text{bad}}(\theta_n)}{B_{\text{bad}}(\theta_n)}$!

> **Concrete Example of the Resultant Catching Non-Integrability:**
> Take $f(x) = \frac{1}{\ln x} = \frac{1}{\theta_1}$ in $K_1 = \mathbb{C}(x)(\theta_1)$ where $\theta_1 = \ln x$, $D(\theta_1) = \frac{1}{x}$. Here $A_1(\theta_1) = 1$ and $B_1(\theta_1) = \theta_1$, so $D(B_1) = \frac{1}{x}$. The Rothstein–Trager resultant is:
> $$R(c) = \operatorname{Res}_{\theta_1}\!\left(1 - c \cdot \frac{1}{x},\;\; \theta_1\right) = 1 - \frac{c}{x} = 0 \implies c = x.$$
> Because $D(c) = D(x) = 1 \neq 0$, $c = x$ is **not a constant**! Thus $\frac{1}{\ln x}$ is **immediately proved non-integrable** in one resultant evaluation.

### Engine 3: Polynomial / Laurent Part ($P(\theta_n)$) & Risch Differential Equation
- **Case A ($\theta_n = \ln u_n$ is logarithmic):** $P(\theta_n) = \sum_{k=0}^d p_k \theta_n^k$ ($p_k \in K_{n-1}$) is reduced top-down from degree $d$ to $0$ by recursively integrating $p_d \in K_{n-1}$ (just as in Document 1, Example C for $\ln(e - \ln x)$). Any step that fails leaves a unique minimal-degree logarithmic residual.
- **Case B ($\theta_n = \exp u_n$ is exponential):** $P(\theta_n) = \sum_{k=-M}^{N} p_k \theta_n^k$ is a Laurent polynomial. Because $D(y_k \theta_n^k) = (D(y_k) + k\,D(u_n)\,y_k)\theta_n^k$, **distinct modes $k \in \mathbb{Z}$ NEVER interact**!
  - Mode $k = 0$: $p_0 \in K_{n-1}$ recurses one level down the tower ($K_{n-1}$).
  - Each mode $k \neq 0$: decouples into an independent **Risch Differential Equation (RDE)** in $K_{n-1}$:
    $$D(y_k) + k\,D(u_n)\,y_k = p_k, \qquad y_k \in K_{n-1}.$$
    - If solved, $p_k \theta_n^k = D(y_k \theta_n^k)$ is **elementary integrable**.
    - If unsolvable, reducing $p_k$ modulo the image of $y \mapsto D(y) + k D(u_n) y$ yields a **unique minimal-degree canonical residual** $r_k \theta_n^k$ (such as $\frac{1}{x}e^x$, $1 \cdot e^{e^x}$, or $1 \cdot e^{-x^2}$)!

---

## 3.5 Dancing Links (Exact Cover / DLX) vs. Risch–Norman Linear Decomposition

You specifically asked whether **combinatorial decomposition — such as Donald Knuth's Dancing Links (DLX / Algorithm X for Exact Cover)** — can work alongside simplification and resultants to dissolve an EML tree into integrable pieces.

Let us analyze this rigorously so we use DLX **where it genuinely gives an exact combinatorial solution** and use linear algebra / resultants **where Boolean 0-1 cover cannot apply**.

### 3.5.1 Why Raw Derivative Matching Is Linear Algebra, Not 0-1 Exact Cover
In Knuth's **Exact Cover** problem, we are given a binary matrix $M \in \{0, 1\}^{R \times N}$ (rows = candidate pieces, columns = target elements) and look for a subset of rows $S \subseteq \{1, \dots, R\}$ with weights $w_r \in \{0, 1\}$ such that:

$$\sum_{r=1}^{R} w_r M_{r, c} = 1 \quad \forall c \in \{1, \dots, N\}, \qquad w_r \in \{0, 1\}.$$

Now compare this against expressing an integrand $f = \sum_{c=1}^N b_c m_c$ (a linear combination of transcendental monomials $m_c$) as a sum of derivatives of candidate basis terms $\{g_1, \dots, g_R\}$:

$$\sum_{r=1}^{R} \alpha_r \, \big[D(g_r)\big]_c = b_c \quad \forall c \in \{1, \dots, N\}, \qquad \alpha_r \in C \text{ (continuous field of constants!)}.$$

Three fatal mismatches occur if you try to solve $\sum \alpha_r D(g_r) = f$ with 0-1 Exact Cover:
1. **Non-binary & Fractional / Transcendental Weights:** Even $\int x\,dx = \frac{1}{2}x^2$ requires weight $\alpha_r = \frac{1}{2} \notin \{0, 1\}$, and $\int \operatorname{eml}(\operatorname{eml}(1, x), 1)\,dx = e^e \ln x$ requires $\alpha_r = e^e \in \mathcal{C}_{\text{EML}}$!
2. **Signed Cancellation ("Overlapping Rows"):** Consider $f(x) = x^2 e^x$. Its integral is $(x^2 - 2x + 2)e^x$:
   - $D(x^2 e^x) = x^2 e^x + 2x e^x$
   - $D(x e^x) = x e^x + e^x$
   - $D(e^x) = e^x$
   Notice that columns $x e^x$ and $e^x$ have target $b_c = 0$ in $f(x)$, and are hit **multiple times with opposite signs** ($+2 - 2 = 0$ and $-2 + 2 = 0$)! In 0-1 Exact Cover, overlapping columns are forbidden instead of cancelling!
3. **Polynomial Complexity via Gaussian Elimination:** Solving $M^\top \boldsymbol{\alpha} = \mathbf{b}$ over a field $C$ takes **polynomial time** $O(\min(R, N)^3)$ via Gaussian elimination (whereas 0-1 Exact Cover is NP-complete!). In fact, building the bounded candidate basis $\{g_1, \dots, g_R\}$ from denominator bounds of $f \in K$ and solving $M^\top \boldsymbol{\alpha} = \mathbf{b}$ (plus least-squares / column-echelon projection for the irreducible residual!) is a famous, extraordinarily practical symbolic integration method: the **Risch–Norman ("Parallel Risch" / Heuristic Risch) Algorithm** (Norman & Moore, 1977; Bronstein, 2005)!

### 3.5.2 Three Places Where Dancing Links (DLX) DOES Shine in `eml-integrator`!
Does that mean Dancing Links has no place in `eml-integrator`? **Not at all!** Once the continuous differential algebra is handled by Hermite / Resultants / Risch–Norman, there are **three genuinely discrete combinatorial problems** in an EML integrator where **DLX (Algorithm X / Algorithm C with multiplicity & branch-and-bound)** is an ideal tool:

#### Application 1: Optimal EML Tree Synthesis via Exact AST Tiling (Minimum-Gate EML Compilation)
Suppose our integrator computes an elementary antiderivative in algebraic tower form, e.g.:

$$F(x) = \frac{e^x}{x} - \ln(x - 1) + e - x.$$

Now we must **compile $F(x)$ back into an EML binary tree** $T_F$ using as few `eml` nodes (or as shallow a depth) as possible!
- Naive macro substitution (`+`, `-`, `*`, `/`, `exp`, `ln` each expanded in isolation) produces bloated EML trees of depth $12$–$20$ with dozens of redundant $\exp/\ln$ wrappers.
- Instead, we have a library of **compound EML macro tiles**, each implementing a multi-operator pattern in 1 to 4 `eml` gates:
  - Tile $T_1$: `eml(A, 1)` covers $\exp(A)$ (cost 1)
  - Tile $T_2$: `eml(A, B)` covers $\exp(A) - \ln(B)$ simultaneously (cost 1, covers **3 AST nodes**: `-`, `exp`, `ln`!)
  - Tile $T_3$: `eml(eml(A, B), 1)` covers $\dfrac{\exp(\exp(A))}{B}$ (cost 2, covers **4 AST nodes**!)
  - Tile $T_4$: `eml(1, eml(A, 1))` covers $e - A$ (cost 2)
  - Tile $T_5$: `eml(0_tree, eml(A, 1))` covers $1 - A$ (cost 5, or shared `0` DAG node cost 2)
  - Tile $T_6$: `eml(1, eml(eml(1, B), 1))` covers $\ln(B)$ (cost 3)
- **Exact Cover Formulation for DLX:**
  - **Columns:** Every internal operator node $v \in V_{\text{op}}(\text{AST}(F))$ of the target antiderivative AST.
  - **Rows:** Every valid placement of an EML macro tile $T_k$ rooted at node $v$ matching the local operator pattern at $v$.
  - **Constraint:** Every operator node $v \in V_{\text{op}}(\text{AST}(F))$ must be covered by **exactly one** EML tile!
  - Running **Knuth's Dancing Links (DLX)** with branch-and-bound on total gate count $\sum \operatorname{cost}(r)$ finds the **exact minimum-size EML tree tiling** of the antiderivative!

#### Application 2: Differential Sector Partitioning of Large Additive Spines
When Stage 1 expands an EML tree into an additive sum $f = \sum_{i=1}^M s_i$, each summand $s_i$ depends on a signature of exponential modes $(\theta_{e_1}^{k_1}, \dots, \theta_{e_r}^{k_r})$ and denominator prime factors.
- Two summands $s_i, s_j$ can cancel non-integrable residuals **only if** they lie in the same **differential sector** (same exponential mode tuple for outer exponentials, or linked logarithmic towers).
- Partitioning the set of summands $\{s_1, \dots, s_M\}$ into minimal closed differential sectors (or searching for small zero-residual clusters / integration-by-parts pairs $(u\,dv + v\,du)$ before invoking full multivariate resultants) maps cleanly to hypergraph partitioning / exact set partitioning via DLX + fast modular rank checks.

#### Application 3: Exact-Cover Search over Precomputed Depth-$\le d$ EML Derivative Tables
For bounded-depth synthesis (e.g., testing whether $f(x)$ is a $\{+1, -1\}$-combination or small integer combination of exact derivatives of canonical EML trees of depth $\le 3$):
- Using Knuth's **Algorithm M (Exact Cover with Multiplicities)** over quantized modular evaluations at sample primes $p$, DLX can rapidly prune combinatorial combinations of small EML primitives.

---

## 3.6 End-to-End Architecture Diagram for Dissolving an EML Tree

```mermaid
flowchart TD
    In["Input EML Tree T_f\nLeaves in {1, x}"] --> S1["Stage 1: 7-Rule Bottom-Up Simplifier\n• R1-R5: Cancel exp/ln & hidden zeros\n• R6: Dissolve exp(a - ln b) → e^a / b\n• R7: Trap ln(0) Domain Errors"]
    S1 -- "ln(0) detected" --> Err["Output: DOMAIN_ERROR"]
    S1 -- "Valid expression" --> S2["Stage 2: Regular Tower Extraction\n• Constant subfield C via EML constant normalizer\n• Risch Structure Theorem → K = C(x)(θ_1, ..., θ_n)\n• Partition additive spine by exponential modes"]
    S2 --> S3["Stage 3: Quotient Dissolution K = I_elem(K) ⊕ R\n• Hermite Reduction (peel multiple poles)\n• Rothstein-Trager Resultant Res(A - c D(B), B)\n• Risch Differential Equation (RDE) / Risch-Norman linear solver"]
    S3 --> Check{"Canonical Residual\nr_irred == 0 ?"}
    Check -- "Yes (r_irred = 0)" --> DLX["Stage 4: DLX Exact-Cover AST Tiling\nCompile F_elem back into minimal EML tree T_F"]
    DLX --> OutYes["Output: INTEGRABLE\n• Antiderivative F_elem & minimal EML tree T_F"]
    Check -- "No (r_irred ≠ 0)" --> OutNo["Output: NOT_INTEGRABLE\n• Integrable piece F_part (with EML tree)\n• Irreducible non-integrable kernel r_irred\n• Liouville / Resultant / RDE proof certificate"]
```
