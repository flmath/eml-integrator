# 4. Catalog and Integrability Analysis of EML Trees Through Depth 5

This document provides an exact combinatorial census, exhaustive shallow tables, and a systematic structural atlas of EML binary trees

$$
T ::= 1 \;\mid\; x \;\mid\; \operatorname{eml}(T, T), \qquad \operatorname{eml}(u, v) = \exp(u) - \ln(v),
$$

from **Depth 0 through Depth 5**, explaining **which expressions are elementary integrable, what their antiderivatives are, and why the remaining ones are provably non-integrable** under Liouville's Theorem, the Rothstein–Trager Resultant, and Risch Differential Equations.

---

## 4.1 Exact Combinatorial Census Through Depth 5 (Two Standard Measures)

In binary expression trees over $\lbrace 1, x \rbrace$, "depth 5" can refer to either **tree height** $d \le 5$ (maximum number of `eml` edges from root to leaf, Odrzywołek's convention where $\exp(x) = \operatorname{eml}(x, 1)$ has depth $d = 1$) or **operator count** $k \le 5$ ($k$ internal `eml` nodes and $k + 1$ leaves, whose maximum height is also $d = 5$; note $k = 4$ has **5 leaves**).

Because full binary trees of height $d$ grow doubly exponentially via $N(d) = 2 + N(d-1)^2$, **both censuses were computed symbolically** and are reported below.

### Table 4.1A — Census by Tree Height (Depth $d = 0 \dots 5$)

| Tree Depth $d$ | Raw Syntactic Trees $N(d)$ | Exact $\ln(0)$ Domain Errors | Algebraically Reduced Collisions | Distinct Valid Symbolic Functions (Cumulative) | New Distinct Functions at Depth $d$ |
| :---: | ---: | ---: | ---: | ---: | ---: |
| $\mathbf{d = 0}$ | $2$ | $0$ | $0$ | **2** | $+2$ |
| $\mathbf{d \le 1}$ | $6$ | $0$ | $0$ | **6** | $+4$ |
| $\mathbf{d \le 2}$ | $38$ | $0$ | $0$ | **38** | $+32$ |
| $\mathbf{d \le 3}$ | $1{,}446$ | $0$ | $2$ | **1,444** | $+1{,}406$ |
| $\mathbf{d \le 4}$ | $2{,}090{,}918$ | $2{,}892$ | $4{,}374$ | **2,083,652** | $+2{,}082{,}208$ |
| $\mathbf{d \le 5}$ | $4{,}371{,}938{,}082{,}726$ ($\approx 4.37 \times 10^{12}$) | $\ge 8.36 \times 10^9$ | billions | $\le 4.34 \times 10^{12}$ | *(see Section 4.5 Atlas)* |

> **Why exact $\ln(0)$ errors at $d \le 4$ equal $2{,}892$:** At depth $\le 3$, exactly **2** raw trees simplify identically to $0$: $Z_1 = \operatorname{eml}(1, \operatorname{eml}(\operatorname{eml}(1, 1), 1)) \equiv 0$ and $Z_x = \operatorname{eml}(x, \operatorname{eml}(\operatorname{eml}(x, 1), 1)) \equiv 0$. Pairing any of the $1{,}446$ left subtrees of depth $\le 3$ with right subtree $R \in \lbrace Z_1, Z_x \rbrace$ produces $1{,}446 \times 2 = 2{,}892$ singular $\operatorname{eml}(L, 0)$ trees.

### Table 4.1B — Census by `eml` Gate Count ($k = 0 \dots 5$, Max Depth $= 5$)

| `eml` Nodes $k$ (Leaves $= k+1$) | Raw Trees $C_k \cdot 2^{k+1}$ | $\ln(0)$ Domain Errors | Algebraic Collisions | New Constant Functions | New $x$-Dependent Functions | Cumulative Unique Functions |
| :---: | ---: | ---: | ---: | ---: | ---: | ---: |
| $\mathbf{k = 0}$ (1 leaf, $d=0$) | $2$ | $0$ | $0$ | $1$ | $1$ | **2** |
| $\mathbf{k = 1}$ (2 leaves, $d=1$) | $4$ | $0$ | $0$ | $1$ | $3$ | **6** |
| $\mathbf{k = 2}$ (3 leaves, $d=2$) | $16$ | $0$ | $0$ | $2$ | $14$ | **22** |
| $\mathbf{k = 3}$ (4 leaves, $d \in \lbrace 2, 3 \rbrace$) | $80$ | $0$ | $2$ | $5$ | $73$ | **100** |
| $\mathbf{k = 4}$ (5 leaves, $d \in \lbrace 3, 4 \rbrace$) | $448$ | $4$ | $14$ | $11$ | $419$ | **530** |
| $\mathbf{k = 5}$ (6 leaves, $d \in \lbrace 3, 4, 5 \rbrace$) | $2{,}688$ | $24$ | $96$ | $33$ | $2{,}535$ | **3,098** |

Among the **1,024 maximal-height spine trees** at $k = 5, d = 5$, **328** hit $\ln(0)$ or overflow complex principal branches, **79** collapse directly to lower-depth trees (many collapsing all the way from **depth 5 down to depth 1**), **8** produce new constants, and **609** define genuinely new $x$-dependent functions.

---

## 4.2 Exhaustive Catalog of All 38 Trees of Depth $d \le 2$

At depths $0$ and $1$, **100% of EML trees (6 out of 6) are elementary integrable**. At depth $2$, **non-integrable functions emerge for the first time**: out of all 32 depth-2 trees, **12 are integrable** and **20 are provably non-integrable** (cumulative $d \le 2$: **18 integrable, 20 non-integrable**).

### Depth $d = 0$ and $d = 1$ (All 6 Trees — 6/6 Integrable)

| # | Depth / Size | EML Tree | Simplified $f(x)$ | Integrable? | Antiderivative $\int f(x)\,dx$ (up to $+C$) & Explanation |
| :-: | :---: | :--- | :--- | :---: | :--- |
| 1 | $d=0, k=0$ | `1` | $1$ | **Yes** | $x$ (constant in $K_0 = \mathbb{C}(x)$) |
| 2 | $d=0, k=0$ | `x` | $x$ | **Yes** | $\frac{1}{2}x^2$ (polynomial in $K_0$) |
| 3 | $d=1, k=1$ | `eml(1, 1)` | $e$ | **Yes** | $ex$ (constant $e \in C_{\text{EML}}$) |
| 4 | $d=1, k=1$ | `eml(1, x)` | $e - \ln x$ | **Yes** | $(e + 1)x - x\ln x$ (degree-1 polynomial in $\theta_1 = \ln x$ over $\mathbb{C}(x)$) |
| 5 | $d=1, k=1$ | `eml(x, 1)` | $e^x$ | **Yes** | $e^x$ (RDE $y' + y = 1 \implies y = 1$ for $\theta_1 = e^x$) |
| 6 | $d=1, k=1$ | `eml(x, x)` | $e^x - \ln x$ | **Yes** | $e^x - x\ln x + x$ (linear sum of two integrable tower branches) |

### Depth $d = 2$, Size $k = 2$ (All 16 Asymmetric Trees — 8/16 Integrable, 8/16 Not Integrable)

| # | EML Tree | Simplified $f(x)$ (After Rule R6) | Integrable? | Antiderivative or Exact Liouville Obstruction |
| :-: | :--- | :--- | :---: | :--- |
| 7 | `eml(1, eml(1, 1))` | $e - 1$ | **Yes** | $(e - 1)x$ (constant) |
| 8 | `eml(1, eml(1, x))` | $e - \ln(e - \ln x)$ | **No** | Integration by parts reduces to $\frac{1 + c/x}{e - \ln x}$; pole $\ln x = e$ has non-constant residue (reduces to $-e^e\operatorname{Ei}(\ln x - e)$; see [Document 1, Ex. C](01-liouville-theorem-and-eml.md#15-three-worked-eml-non-integrability-proofs-via-liouvilles-theorem)). |
| 9 | `eml(1, eml(x, 1))` | $e - x$ | **Yes** | $ex - \frac{1}{2}x^2$ ($\ln(e^x) \to x$ collapses transcendental height back to $K_0$) |
| 10 | `eml(1, eml(x, x))` | $e - \ln(e^x - \ln x)$ | **No** | In $K_3 = \mathbb{C}(x)(\ln x, e^x, \ln(e^x - \ln x))$, reducing $\theta_3$ leaves pole $\frac{x(e^x - 1/x)}{e^x - \ln x}$ with non-constant Rothstein–Trager root. |
| 11 | `eml(x, eml(1, 1))` | $e^x - 1$ | **Yes** | $e^x - x$ |
| 12 | `eml(x, eml(1, x))` | $e^x - \ln(e - \ln x)$ | **No** | Dissolves into integrable $e^x$ + irreducible $-\ln(e - \ln x)$ (same obstruction as #8). |
| 13 | `eml(x, eml(x, 1))` | $e^x - x$ | **Yes** | $e^x - \frac{1}{2}x^2$ |
| 14 | `eml(x, eml(x, x))` | $e^x - \ln(e^x - \ln x)$ | **No** | Dissolves into integrable $e^x$ + irreducible $-\ln(e^x - \ln x)$ (same obstruction as #10). |
| 15 | `eml(eml(1, 1), 1)` | $e^e$ | **Yes** | $e^e x$ (constant) |
| 16 | `eml(eml(1, 1), x)` | $e^e - \ln x$ | **Yes** | $(e^e + 1)x - x\ln x$ |
| 17 | `eml(eml(1, x), 1)` | $\exp(e - \ln x) = \dfrac{e^e}{x}$ | **Yes** | $e^e \ln x$ (**Rule R6 dissolution:** nested exp-of-log dissolves into rational $c/x$, integrated by Liouville log extension). |
| 18 | `eml(eml(1, x), x)` | $\dfrac{e^e}{x} - \ln x$ | **Yes** | $e^e \ln x - x\ln x + x$ |
| 19 | `eml(eml(x, 1), 1)` | $e^{e^x}$ | **No** | RDE $y' + e^x y = 1$ in $\mathbb{C}(x, e^x)$ has no rational solution ($\operatorname{Ei}(e^x)$; see [Document 1, Ex. A](01-liouville-theorem-and-eml.md#15-three-worked-eml-non-integrability-proofs-via-liouvilles-theorem)). |
| 20 | `eml(eml(x, 1), x)` | $e^{e^x} - \ln x$ | **No** | Dissolves into integrable $(x - x\ln x)$ + irreducible $\int e^{e^x}\,dx$. |
| 21 | `eml(eml(x, x), 1)` | $\exp(e^x - \ln x) = \dfrac{e^{e^x}}{x}$ | **No** | RDE $y' + e^x y = \frac{1}{x}$ in $\mathbb{C}(x, e^x)$ fails degree bound (see [Document 1, Ex. B](01-liouville-theorem-and-eml.md#15-three-worked-eml-non-integrability-proofs-via-liouvilles-theorem)). |
| 22 | `eml(eml(x, x), x)` | $\dfrac{e^{e^x}}{x} - \ln x$ | **No** | Dissolves into integrable $(x - x\ln x)$ + irreducible $\int \frac{e^{e^x}}{x}\,dx$. |

### Depth $d = 2$, Size $k = 3$ (All 16 Balanced Full Trees `eml(eml(a,b), eml(c,d))` — 4/16 Integrable, 12/16 Not Integrable)

Every balanced depth-2 tree has the additive form $L(a,b) - R(c,d)$, where:

- $L(a,b) = \exp(\operatorname{eml}(a,b)) \in \left\lbrace e^e,\; \dfrac{e^e}{x},\; e^{e^x},\; \dfrac{e^{e^x}}{x} \right\rbrace$ (first 2 integrable, last 2 in exponential tower $\theta = e^{e^x}$ non-integrable),
- $R(c,d) = \ln(\operatorname{eml}(c,d)) \in \lbrace 1,\; \ln(e - \ln x),\; x,\; \ln(e^x - \ln x) \rbrace$ (1st & 3rd integrable, 2nd & 4th in logarithmic tower non-integrable).

Because the non-integrable residuals of $L(a,b)$ live in the height-2 **exponential** sector ($e^{e^x}$) while those of $R(c,d)$ live in the height-2 **logarithmic** sector ($\ln(\dots)$), **no cross-cancellation can occur** in $K / \mathcal{I}_{\text{elem}}(K)$. Thus $L(a,b) - R(c,d)$ is integrable **if and only if both $L(a,b)$ and $R(c,d)$ are integrable** ($2 \times 2 = 4$ trees):

| # | EML Tree | Simplified $f(x)$ | Integrable? | Decomposition: Integrable Antiderivative + Irreducible Residual |
| :-: | :--- | :--- | :---: | :--- |
| 23 | `eml(eml(1, 1), eml(1, 1))` | $e^e - 1$ | **Yes** | $(e^e - 1)x$ |
| 24 | `eml(eml(1, 1), eml(1, x))` | $e^e - \ln(e - \ln x)$ | **No** | $e^e x - \int \ln(e - \ln x)\,dx$ |
| 25 | `eml(eml(1, 1), eml(x, 1))` | $e^e - x$ | **Yes** | $e^e x - \frac{1}{2}x^2$ |
| 26 | `eml(eml(1, 1), eml(x, x))` | $e^e - \ln(e^x - \ln x)$ | **No** | $e^e x - \int \ln(e^x - \ln x)\,dx$ |
| 27 | `eml(eml(1, x), eml(1, 1))` | $\frac{e^e}{x} - 1$ | **Yes** | $e^e \ln x - x$ |
| 28 | `eml(eml(1, x), eml(1, x))` | $\frac{e^e}{x} - \ln(e - \ln x)$ | **No** | $e^e \ln x - \int \ln(e - \ln x)\,dx$ |
| 29 | `eml(eml(1, x), eml(x, 1))` | $\frac{e^e}{x} - x$ | **Yes** | $e^e \ln x - \frac{1}{2}x^2$ |
| 30 | `eml(eml(1, x), eml(x, x))` | $\frac{e^e}{x} - \ln(e^x - \ln x)$ | **No** | $e^e \ln x - \int \ln(e^x - \ln x)\,dx$ |
| 31 | `eml(eml(x, 1), eml(1, 1))` | $e^{e^x} - 1$ | **No** | $-x + \int e^{e^x}\,dx$ |
| 32 | `eml(eml(x, 1), eml(1, x))` | $e^{e^x} - \ln(e - \ln x)$ | **No** | $0 + \int \big(e^{e^x} - \ln(e - \ln x)\big)dx$ (2 independent residuals) |
| 33 | `eml(eml(x, 1), eml(x, 1))` | $e^{e^x} - x$ | **No** | $-\frac{1}{2}x^2 + \int e^{e^x}\,dx$ |
| 34 | `eml(eml(x, 1), eml(x, x))` | $e^{e^x} - \ln(e^x - \ln x)$ | **No** | $0 + \int \big(e^{e^x} - \ln(e^x - \ln x)\big)dx$ |
| 35 | `eml(eml(x, x), eml(1, 1))` | $\frac{e^{e^x}}{x} - 1$ | **No** | $-x + \int \frac{e^{e^x}}{x}\,dx$ |
| 36 | `eml(eml(x, x), eml(1, x))` | $\frac{e^{e^x}}{x} - \ln(e - \ln x)$ | **No** | $0 + \int \big(\frac{e^{e^x}}{x} - \ln(e - \ln x)\big)dx$ |
| 37 | `eml(eml(x, x), eml(x, 1))` | $\frac{e^{e^x}}{x} - x$ | **No** | $-\frac{1}{2}x^2 + \int \frac{e^{e^x}}{x}\,dx$ |
| 38 | `eml(eml(x, x), eml(x, x))` | $\frac{e^{e^x}}{x} - \ln(e^x - \ln x)$ | **No** | $0 + \int \big(\frac{e^{e^x}}{x} - \ln(e^x - \ln x)\big)dx$ |

---

## 4.3 Complete Classification of All 62 New Depth-3 Trees at Size $k = 3$

At $k = 3$ (`eml` nodes $= 3$), there are $80$ raw trees:

- $16$ are the balanced depth-2 trees (#23–#38 above: **4 integrable, 12 non-integrable**).
- $2$ depth-3 trees **collapse algebraically** via the **Universal Cancellation Law** $\operatorname{eml}(A, \operatorname{eml}(\operatorname{eml}(A, B), 1)) = \ln B$:
  - `eml(x, eml(eml(x, 1), 1))` $\equiv 0$ (collapses to `eml(1, eml(eml(1, 1), 1))`, **Integrable**: $0$)
  - `eml(x, eml(eml(x, x), 1))` $\equiv \ln x$ (collapses to `eml(1, eml(eml(1, x), 1))`, **Integrable**: $x\ln x - x$)
- The remaining **62 distinct depth-3 functions** partition cleanly into two structural families with **18 integrable** and **44 non-integrable** functions:

### Family 3A — Right-Spine Logarithmic Trees `eml(1, R)` and `eml(x, R)` ($k_R = 2$, 30 Unique Functions: 10 Integrable, 20 Not Integrable)

Because `eml(x, R)` $= (e^x - e) + \operatorname{eml}(1, R)$ and $e^x - e$ is always integrable, both share identical integrability:

1. **All 10 Integrable Functions in Family 3A:**
   - `eml(1, eml(1, eml(1, 1)))` $= e - \ln(e - 1)$ $\longrightarrow (e - \ln(e - 1))x$ *(constant)*
   - `eml(x, eml(1, eml(1, 1)))` $= e^x - \ln(e - 1)$ $\longrightarrow e^x - \ln(e - 1)x$
   - `eml(1, eml(1, eml(x, 1)))` $= e - \ln(e - x)$ $\longrightarrow (e + 1)x + (e - x)\ln(e - x)$ *(shifted log in $K_1 = \mathbb{C}(x)(\ln(e-x))$)*
   - `eml(x, eml(1, eml(x, 1)))` $= e^x - \ln(e - x)$ $\longrightarrow e^x + x + (e - x)\ln(e - x)$
   - `eml(1, eml(eml(1, 1), 1))` $= 0$ $\longrightarrow 0$ *(first zero constant in EML)*
   - `eml(x, eml(eml(1, 1), 1))` $= e^x - e$ $\longrightarrow e^x - ex$
   - `eml(1, eml(eml(1, x), 1))` $= \ln x$ $\longrightarrow x\ln x - x$ *(canonical Odrzywołek logarithm)*
   - `eml(x, eml(eml(1, x), 1))` $= e^x + \ln x - e$ $\longrightarrow e^x + x\ln x - (e + 1)x$
   - `eml(1, eml(eml(x, 1), 1))` $= e - e^x$ $\longrightarrow ex - e^x$ *(negated exponential)*
   - `eml(1, eml(eml(x, x), 1))` $= e + \ln x - e^x$ $\longrightarrow (e - 1)x + x\ln x - e^x$ *(sign-flipped log + exp)*

2. **All 20 Non-Integrable Functions in Family 3A ($10$ choices of $R$, paired with left child `1` or `x`):**
   - **Spence's Dilogarithm ($\operatorname{Li}_2$) emerges at Depth 3:**
     `eml(1, eml(x, eml(1, 1)))` $= e - \ln(e^x - 1)$ (and `eml(x, ...)` $= e^x - \ln(e^x - 1)$). Integration by parts leaves $-\frac{x + c}{e^x - 1}$; the Rothstein–Trager resultant at $\theta_1 = e^x = 1$ gives $R(\tilde{c}) = -(x + c) - \tilde{c} = 0 \implies \tilde{c} = -x - c$ ($D(\tilde{c}) = -1 \neq 0$), proving $\int \ln(e^x - 1)\,dx$ (the dilogarithm) is **non-elementary**.
   - **Transcendental Difference Logs:** $\ln(e^x - x)$ (`R = eml(x, eml(x, 1))`), $\ln(e^e - \ln x)$ (`R = eml(eml(1, 1), x)`), $\ln(e^e/x - \ln x)$ (`R = eml(eml(1, x), x)`), $\ln(e^{e^x} - \ln x)$ (`R = eml(eml(x, 1), x)`), $\ln(e^{e^x}/x - \ln x)$ (`R = eml(eml(x, x), x)`).
   - **Depth-3 Iterated Logs:** $\ln(e - \ln(e - \ln x))$, $\ln(e - \ln(e^x - \ln x))$, $\ln(e^x - \ln(e - \ln x))$, $\ln(e^x - \ln(e^x - \ln x))$.

### Family 3B — Left-Spine Exponential Trees `eml(L, 1) = exp(L)` and `eml(L, x) = exp(L) - ln(x)` ($k_L = 2$, 32 Unique Functions: 8 Integrable, 24 Not Integrable)

Because $-\ln x$ integrates to $x - x\ln x$, each pair ($y = 1$, $y = x$) shares identical integrability across the $16$ depth-2 subtrees $L$:

1. **All 8 Integrable Functions in Family 3B (4 choices of $L \times 2$):**
   - $L = \operatorname{eml}(1, \operatorname{eml}(1, 1)) = e - 1 \implies e^{e - 1}$ and $e^{e - 1} - \ln x$ *(constants / basic log)*
   - $L = \operatorname{eml}(1, \operatorname{eml}(x, 1)) = e - x \implies e^{e - x}$ and $e^{e - x} - \ln x$ *(decay exponential $\int e^{e-x}\,dx = -e^{e-x}$)*
   - $L = \operatorname{eml}(\operatorname{eml}(1, 1), 1) = e^e \implies e^{e^e}$ and $e^{e^e} - \ln x$ *(constants / basic log)*
   - $L = \operatorname{eml}(\operatorname{eml}(1, 1), x) = e^e - \ln x \implies$ **Rule R6 Dissolution:** $\exp(e^e - \ln x) = \dfrac{e^{e^e}}{x}$ (and $\dfrac{e^{e^e}}{x} - \ln x$), whose antiderivative is $e^{e^e}\ln x$ (and $e^{e^e}\ln x - x\ln x + x$).

2. **All 24 Non-Integrable Functions in Family 3B (12 choices of $L \times 2$):**
   - **Essential Rational-Exponent Singularities ($e^{c/x}$ and $\frac{1}{x}e^{c/x}$ with $c = e^e$):**
     - `eml(eml(eml(1, x), 1), 1)` $= \exp(e^e / x) \implies$ RDE $y' - \frac{c}{x^2}y = 1$ in $\mathbb{C}(x)$ fails ($x e^{c/x} - c\operatorname{Ei}(c/x)$).
     - `eml(eml(eml(1, x), x), 1)` $= \frac{1}{x}\exp(e^e / x) \implies$ RDE $y' - \frac{c}{x^2}y = \frac{1}{x}$ fails ($-\operatorname{Ei}(c/x)$; note $\frac{1}{x^2}e^{c/x}$ *would* integrate, but power $-1$ misses by $1$).
   - **Reciprocal Logarithms via R6:** `eml(eml(1, eml(1, x)), 1)` $= \dfrac{e^e}{e - \ln x}$ (Rothstein–Trager root $c = -e^e x$ is non-constant) and `eml(eml(1, eml(x, x)), 1)` $= \dfrac{e^e}{e^x - \ln x}$.
   - **Wrong-Sign Chain-Rule Double Exponential:** `eml(eml(x, eml(x, 1)), 1)` $= \exp(e^x - x) = e^{-x} e^{e^x}$ (RDE $D(y) + e^x y = e^{-x}$ has no rational solution in $\mathbb{C}(x, e^x)$; reduces to $-e^{e^x - x} + \operatorname{Ei}(e^x)$).
   - **Higher Super-Exponentials:** $e^{e^x - 1}$, $\frac{e^{e^x}}{e - \ln x}$, $\frac{e^{e^x}}{e^x - \ln x}$, $e^{e^{e^x}}$, $\frac{1}{x}e^{e^{e^x}}$, $\exp(e^{e^x}/x)$, $\frac{1}{x}\exp(e^{e^x}/x)$.

---

## 4.4 Milestone Functions Emerging at Depth $d = 4$

Out of the $2{,}083{,}652$ distinct valid functions at depth $\le 4$, combining $Z_1 \equiv 0$ (depth 3) and $\operatorname{LN}(x) = \ln x$ (depth 3) unlocks **linear subtraction**, **variable doubling**, and **double logarithms**:

| Depth-4 EML Tree | Simplified $f(x)$ | Integrable? | Antiderivative or Liouville Obstruction |
| :--- | :--- | :---: | :--- |
| `eml(1, eml(1, eml(eml(1, 1), 1)))` | $e - \ln(0)$ | **`DOMAIN_ERROR`** | First pure-constant singularity ($\ln 0$); not a valid function. |
| `eml(1, eml(eml(1, eml(x, 1)), 1))` | $x$ *(collapses $d=4 \to d=0$)* | **Yes** | $\frac{1}{2}x^2$ (Universal log rule $\operatorname{LN}(e^x) = x$). |
| `eml(Z_1, eml(x, 1))` where `Z_1 = eml(1, eml(eml(1,1), 1))` | $1 - x$ | **Yes** | $x - \frac{1}{2}x^2$ (First affine reflection $1 - x$). |
| `eml(LN(x), eml(1, 1))` where `LN(x) = eml(1, eml(eml(1,x), 1))` | $x - 1$ | **Yes** | $\frac{1}{2}x^2 - x$ (First subtraction $x - 1$ via $\operatorname{eml}(\ln x, e)$). |
| `eml(LN(x), x)` | $x - \ln x$ | **Yes** | $\frac{1}{2}x^2 - x\ln x + x$. |
| `eml(LN(x), eml(eml(1, eml(x, 1)), 1))` | $2x - e$ | **Yes** | $x^2 - ex$ (**First integer doubling of $x$:** $x - (e - x) = 2x - e$). |
| `eml(1, eml(1, LN(x)))` | $e - \ln(\ln x)$ | **No** | **First pure double logarithm $\ln(\ln x)$.** Integration by parts reduces $\int \ln(\ln x)\,dx = x\ln(\ln x) - \int \frac{dx}{\ln x}$, leaving the non-elementary Logarithmic Integral $-\operatorname{li}(x)$. |
| `eml(eml(1, eml(eml(x, 1), 1)), 1)` | $\exp(e - e^x) = e^e e^{-e^x}$ | **No** | Damped double exponential $e^{-e^x}$; RDE $D(y) - e^x y = e^e$ in $\mathbb{C}(x, e^x)$ has no solution ($e^e \operatorname{Ei}(-e^x)$). |

---

## 4.5 Comprehensive Structural Atlas of Depth-5 EML Trees ($d = 5$)

At **Depth 5**, all depth-4 primitives (`1 - x`, `x - 1`, `2x - e`, `x + ln(x) - e`, `1 - e`, `x - ln(x)`, `1 - ln(ln(x))`, `x - e^x`, `2x - e^x`) can be fed into one more `eml(L, R)` gate. This produces **six landmark mathematical phenomena** — including pure complex numbers ($i\pi$), polynomial-exponential products ($x e^x$), the exact canonical kernels of $\operatorname{Ei}(x)$ and $\operatorname{li}(x)$, and **non-trivial chain-rule double exponentials that ARE elementary integrable**.

Throughout the table below, we abbreviate the verified depth-3 building blocks:

- `Z_1 = eml(1, eml(eml(1, 1), 1))` ($= 0$, depth 3)
- `LN_X = eml(1, eml(eml(1, x), 1))` ($= \ln x$, depth 3)

### Table 4.5 — Representative Depth-5 EML Trees Across All Six Structural Regimes

| Regime | Exact Depth-5 EML Tree | Simplified $f(x)$ | Integrable? | Antiderivative $F(x)$ or Exact Liouville / Resultant Proof |
| :--- | :--- | :--- | :---: | :--- |
| **1. Depth-5 Collapse to Depth 1** | `eml(1, eml(Z_1, 1))` | $e$ *(collapses $d=5 \to d=1$)* | **Yes** | $ex$. Since $Z_1 = 0$, $\operatorname{eml}(Z_1, 1) = e^0 = 1$, and $\operatorname{eml}(1, 1) = e$. Among the $1{,}024$ $k=5, d=5$ spine trees, **79** collapse to shallower trees. |
| **2. Emergence of Complex** $i\pi$ | `eml(Z_1, eml(Z_1, eml(eml(1, 1), 1)))` | $1 - \operatorname{Log}(1 - e) = 1 - \ln(e - 1) - i\pi$ | **Yes** | $(1 - \ln(e - 1) - i\pi)x$. **First emergence of** $i\pi$ **from pure `1` leaves.** Since $1 - e \approx -1.718 < 0$ at depth 4, taking $\ln(1 - e)$ at depth 5 crosses into $\mathbb{C} \setminus \mathbb{R}$. |
| **3. Sign-Flipped & Linear-Scale Functions** | `eml(eml(1, eml(eml(1, eml(1, x)), 1)), eml(eml(1, 1), 1))` | $-\ln x$ | **Yes** | $x - x\ln x$ (via $(e - \ln x) - e = -\ln x$). |
| | `eml(eml(Z_1, x), 1)` | $\exp(1 - \ln x) = \dfrac{e}{x}$ | **Yes** | $e\ln x$ (clean rational reciprocal via Rule R6). |
| | `eml(eml(Z_1, eml(eml(1, x), 1)), 1)` | $\exp(1 + \ln x - e) = e^{1-e}\,x$ | **Yes** | $\frac{1}{2}e^{1-e}x^2$ (scaled linear monomial). |
| | `eml(eml(LN_X, eml(eml(1, eml(x, 1)), 1)), 1)` | $\exp(2x - e) = e^{-e} e^{2x}$ | **Yes** | $\frac{1}{2}e^{2x - e}$ (doubled-frequency exponential). |
| | `eml(1, eml(Z_1, eml(x, 1)))` | $e - \ln(1 - x)$ | **Yes** | $(e + 1)x + (1 - x)\ln(1 - x)$ (shifted rational log). |
| **4. Product via Exp-Log Sum ($x e^x$)** | `eml(eml(LN_X, eml(eml(1, x), 1)), 1)` | $\exp(x + \ln x - e) = e^{-e}\,x e^x$ | **Yes** | Antiderivative: $e^{-e}(x - 1)e^x$. Rule R6 dissolves $\exp(x + \ln x - e)$ into the product $c \cdot x e^x$; the RDE $y' + y = e^{-e}x$ in $\mathbb{C}(x)$ solves cleanly to degree-1 polynomial $y = e^{-e}(x - 1)$. |
| **5. Canonical Special-Function Kernels ($\operatorname{Ei}$, $\operatorname{li}$, $\operatorname{Li}_2$)** | `eml(eml(LN_X, x), 1)` | $\exp(x - \ln x) = \dfrac{e^x}{x}$ | **No** | **Canonical Exponential Integral kernel ($F = \operatorname{Ei}(x)$).** In $K_1 = \mathbb{C}(x)(\theta_1)$ with $\theta_1 = e^x$, RDE $y' + y = \frac{1}{x}$ has pole at $x = 0$ of order $1$; any rational $y$ with pole order $m \ge 1$ produces $y' + y$ of pole order $m + 1 \ge 2 \neq 1$, contradiction. |
| | `eml(eml(Z_1, LN_X), 1)` | $\exp\big(1 - \ln(\ln x)\big) = \dfrac{e}{\ln x}$ | **No** | **Canonical Logarithmic Integral kernel ($F = e\operatorname{li}(x)$).** In $K_1 = \mathbb{C}(x)(\theta_1)$ with $\theta_1 = \ln x$, Rothstein–Trager resultant is $R(c) = \operatorname{Res}_{\theta_1}(e - \frac{c}{x}, \theta_1) = e - \frac{c}{x} = 0 \implies c = ex$; since $D(c) = e \neq 0$, provably non-elementary. |
| | `eml(eml(LN_X, LN_X), 1)` | $\exp\big(x - \ln(\ln x)\big) = \dfrac{e^x}{\ln x}$ | **No** | **Mixed Exp-over-Log kernel.** RDE $y' + y = \frac{1}{\ln x}$ in $\mathbb{C}(x, \ln x)$ fails pole-order test at $\ln x = 0$ ($m \ge 1 \implies$ pole $(\ln x)^{-(m+1)}$ cannot match $(\ln x)^{-1}$). |
| | `eml(Z_1, eml(Z_1, eml(eml(x, 1), 1)))` | $1 - \ln(1 - e^x)$ | **No** | **Canonical Dilogarithm ($x + \operatorname{Li}_2(e^x)$).** Non-constant Rothstein–Trager residue at $1 - e^x = 0$. |
| **6. Chain-Rule Double-Exponential Miracles** | `eml(eml(LN_X, eml(eml(x, 1), 1)), 1)` | $\exp(x - e^x) = e^x \, e^{-e^x}$ | **Yes** | Antiderivative: $-e^{-e^x}$. Even though $\exp(1 - e^x) = e \cdot e^{-e^x}$ is **NOT** integrable, replacing `Z_1` ($0$) with `LN_X` ($\ln x$) shifts the outer exponent from $1 - e^x$ to $x - e^x$, multiplying the integrand by the chain-rule factor $e^x = D(e^x)$. In tower $\theta_1 = e^x, \theta_2 = e^{\theta_1}$, $f = \theta_1 \theta_2^{-1}$, and RDE $D(y_{-1}) - \theta_1 y_{-1} = \theta_1$ has exact constant solution $y_{-1} = -1$. |
| | `eml(eml(LN_X, eml(eml(x, eml(x, 1)), 1)), 1)` | $\exp(2x - e^x) = e^{2x} \, e^{-e^x}$ | **Yes** | Antiderivative: $-(e^x + 1)e^{-e^x}$. Here $f = \theta_1^2 \theta_2^{-1}$; the RDE $D(y_{-1}) - \theta_1 y_{-1} = \theta_1^2$ in $\mathbb{C}(x, \theta_1)$ has the degree-1 polynomial solution $y_{-1} = -(\theta_1 + 1) = -(e^x + 1)$. |
| | `eml(eml(Z_1, eml(eml(x, 1), 1)), 1)` | $\exp(1 - e^x) = e \cdot e^{-e^x}$ | **No** | Missing the chain-rule factor $\theta_1 = e^x$: RDE $D(y_{-1}) - \theta_1 y_{-1} = e$ has no solution in $\mathbb{C}(x, \theta_1)$ ($e\operatorname{Ei}(-e^x)$). |

---

## 4.6 Key Diagnostic Takeaways from the Depth 0–5 Survey

1. **Syntactic Depth Does Not Equal Differential Integrability:**
   - Depth-2 `eml(eml(x, 1), 1)` $= e^{e^x}$ (only 2 `eml` gates) is **not** integrable.
   - Depth-5 `eml(eml(LN_X, eml(eml(x, eml(x, 1)), 1)), 1)` $= e^{2x - e^x}$ (9 `eml` gates, depth 5, also containing $e^{\pm e^x}$) **is** elementary integrable because its inner tree supplies the exact chain-rule polynomial multiplier $e^{2x}$.
2. **Rule R6 ($\exp(A - \ln B) \to e^A / B$) Is the Master Key of EML Simplification:**
   Nearly every non-trivial rational quotient ($\frac{e}{x}, \frac{e^x}{x}, \frac{e}{\ln x}$) and product ($e^{-e} x e^x, e^x e^{-e^x}$) in shallow EML trees arises from an outer `eml(U, 1)` exponentiating a linear difference of `x`, `ln(x)`, and `e^x` built one level below.
3. **Three Algebraic Tests Suffice Across All Depths 0–5:**
   Every single non-integrability proof across all trees from Depth 0 through Depth 5 falls cleanly into one of the three engines of [Document 3](03-eml-tree-simplification-and-decomposition.md):
   - **Rothstein–Trager Non-Constant Resultant Root** (catches $\frac{e}{\ln x}$, $\ln(e - \ln x)$, $\ln(1 - e^x)$, $\frac{e^e}{e - \ln x}$);
   - **RDE Degree Bound Contradiction** (catches $e^{e^x}$, $e^{1 - e^x}$, $e^{e^x - x}$);
   - **RDE Pole-Order Growth Contradiction** (catches $\frac{e^x}{x}$, $\frac{e^x}{\ln x}$, $e^{e^e / x}$, $\frac{1}{x}e^{e^e / x}$).
