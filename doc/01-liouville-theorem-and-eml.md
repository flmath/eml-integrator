# 1. Liouville's Theorem and Its Adaptation to the EML Operator

This document establishes the mathematical foundation for deciding whether a function represented using Andrzej Odrzywołek's universal binary operator,

$$\operatorname{eml}(x, y) = \exp(x) - \ln(y),$$

possesses an **elementary antiderivative** $F(x)$ satisfying $F'(x) = f(x)$, and characterizes the exact structural form that $F(x)$ must take in both classical differential algebra and the uniform EML binary-tree grammar.

---

## 1.1 Differential Fields and Classical Elementary Towers

Symbolic integration operates algebraically rather than analytically by replacing limits with **differential fields**.

### Definition 1.1 (Differential Field and Constants)
A **differential field** is a pair $(K, D)$ where $K$ is a field of characteristic $0$ and $D : K \to K$ is a **derivation** satisfying:
1. **Additivity:** $D(a + b) = D(a) + D(b)$
2. **Leibniz Rule:** $D(a \cdot b) = D(a)\,b + a\,D(b)$

From these two axioms follow the quotient rule $D(a/b) = (D(a)b - aD(b))/b^2$ and power rule $D(a^n) = n a^{n-1} D(a)$ for all $n \in \mathbb{Z}$.

The **subfield of constants** of $(K, D)$ is:

$$\operatorname{Const}(K) = \{ c \in K \mid D(c) = 0 \}.$$

For functions of a single variable $x$, the base differential field is $K_0 = C(x)$ (rational functions over a constant field $C \subseteq \mathbb{C}$) equipped with $D(x) = 1$ and $D(c) = 0$ for all $c \in C$.

### Definition 1.2 (Elementary Differential Extension)
A differential field extension $E \supseteq K$ is **elementary** over $K$ if there exists a finite tower of intermediate fields

$$K = K_0 \subset K_1 \subset K_2 \subset \dots \subset K_n = E, \qquad K_j = K_{j-1}(\theta_j),$$

such that at each step $j \in \{1, \dots, n\}$, the generator $\theta_j$ is one of three types:
1. **Logarithmic over $K_{j-1}$:** There exists $u_j \in K_{j-1}^\times$ such that
   $$D(\theta_j) = \frac{D(u_j)}{u_j} \qquad \big(\text{written } \theta_j = \ln(u_j)\big).$$
2. **Exponential over $K_{j-1}$:** There exists $u_j \in K_{j-1}$ such that $\theta_j \neq 0$ and
   $$D(\theta_j) = \theta_j \, D(u_j) \qquad \big(\text{written } \theta_j = \exp(u_j)\big).$$
3. **Algebraic over $K_{j-1}$:** There exists a nonzero polynomial $P_j \in K_{j-1}[t]$ such that $P_j(\theta_j) = 0$ (whose derivation $D(\theta_j)$ is uniquely fixed by implicit differentiation of $P_j(\theta_j) = 0$).

A tower is called **transcendental** (or **purely exp-log**) if every generator $\theta_j$ is logarithmic or exponential and **regular / monomeric** if each $\theta_j$ is algebraically independent over $K_{j-1}$ and $\operatorname{Const}(K_n) = \operatorname{Const}(K_0)$.

---

## 1.2 Why EML Collapses the Elementary Vocabulary into Exp-Log Trees

In *All elementary functions from a single binary operator* (arXiv:2603.21852, 2026), Odrzywołek showed that the single binary operator $\operatorname{eml}(u, v) = e^u - \ln v$ together with the constant $1$ and variable $x$ generates all explicit calculator elementary functions over $\mathbb{C}$ via the grammar:

$$T ::= 1 \;\mid\; x \;\mid\; \operatorname{eml}(T, T).$$

Within differential algebra, this corresponds directly to the **exp-log differential closure** of $\mathbb{Q}(x)$:
- **Constants:** $e = \operatorname{eml}(1, 1)$, $0 = \operatorname{eml}(1, \operatorname{eml}(\operatorname{eml}(1, 1), 1))$, $-1 = (e - 1) - e$, $i\pi = \ln(-1)$, $i = \exp(\frac{1}{2}\ln(-1))$.
- **Rational arithmetic ($-, +, \times, \div$):** Built via $\exp(x) = \operatorname{eml}(x, 1)$, $\ln(x) = \operatorname{eml}(1, \operatorname{eml}(\operatorname{eml}(1, x), 1))$, subtraction $u - v = \operatorname{eml}(\ln u, \exp v)$, and multiplication $u \cdot v = \exp(\ln u + \ln v)$.
- **Radicals and powers:** $u^\alpha = \exp(\alpha \ln u)$ (including $\sqrt{u} = \exp(\frac{1}{2}\ln u)$).
- **Trigonometric and inverse trigonometric functions:** Expressible over $\mathbb{C}$ via Euler's identities $\cos u = \frac{e^{iu} + e^{-iu}}{2}$ and $\arctan u = \frac{1}{2i}\ln\frac{1 + iu}{1 - iu}$.

> **Algebraic Subtlety (Solvable Radicals vs. Unsolvable Quintics):**
> Every algebraic extension expressible by radicals (and hence every explicit EML tree) embeds into a pure **exp-log** tower via $\theta = \exp(\frac{1}{q}\ln u)$, where algebraic dependence $(\theta)^q = u$ simply means $\theta$ is *algebraic* rather than *transcendental* over the preceding field. Conversely, implicit algebraic roots of irreducible degree-$\ge 5$ polynomials with unsolvable Galois group (e.g., $t^5 - t - x = 0$) are not expressible by finite radical/exp-log formulas and therefore cannot appear as finite EML trees in the first place. Thus, **every well-defined EML tree defines an element of an exp-log elementary differential tower** $K = C(x)(\theta_1, \dots, \theta_n)$ (allowing algebraic steps of radical type $u^{p/q}$ when rational exponents occur, or purely transcendental steps when normalized).

---

## 1.3 Classical Liouville's Theorem (Strong Form)

The fundamental obstruction to elementary integration was discovered by Joseph Liouville (1835) and modernized in differential algebra by Ostrowski (1946), Rosenlicht (1968), and Risch (1969).

### Theorem 1.3 (Liouville's Theorem — Rosenlicht Formulation)
Let $(K, D)$ be a differential field of characteristic $0$ with constant field $C = \operatorname{Const}(K)$, and let $f \in K$. There exists an elementary differential extension $E \supseteq K$ with $\operatorname{Const}(E) = C$ and an element $F \in E$ such that $D(F) = f$ **if and only if** there exist:
- an element $v_0 \in K$,
- finitely many constants $c_1, \dots, c_m \in \overline{C}$ (the algebraic closure of $C$), and
- finitely many nonzero elements $u_1, \dots, u_m \in (K \cdot \overline{C})^\times$

such that:

$$f = D(v_0) + \sum_{i=1}^{m} c_i \, \frac{D(u_i)}{u_i}.$$

Equivalently, whenever an elementary antiderivative exists, it **can always be written in the form**:

$$F = v_0 + \sum_{i=1}^{m} c_i \ln(u_i), \qquad v_0 \in K,\quad u_i \in (K \cdot \overline{C})^\times,\quad c_i \in \overline{C}.$$

### Why Liouville's Theorem Is So Restrictive ("Conservation of Transcendentals")
Liouville's Theorem states that **integration can never invent arbitrary new structure**:
1. **No new exponentials:** If $e^{g(x)}$ does not already belong to the integrand's field $K$, it can *never* appear usefully in the antiderivative $F(x)$ (any new exponential extension cancels out upon taking traces/residues).
2. **No iterated logarithms beyond depth $+1$:** The antiderivative may introduce $\ln(u_i)$ for $u_i \in K \cdot \overline{C}$, **linearly outside** with constant coefficients $c_i$. It can *never* require $\ln(\ln(u_i))$, $\exp(\ln_{\text{new}})$ outside $K$, or products like $x \cdot \ln(u_i)$ where $\ln(u_i) \notin K$ (because $D(x \ln u_i) = \ln u_i + x \frac{u_i'}{u_i}$ would leak $\ln u_i \notin K$ into $f \in K$).
3. **No new algebraic irrationalities in $x$:** No new square roots $\sqrt{u(x)} \notin K \cdot \overline{C}$ can appear in $F(x)$; only algebraic *constants* $c_i \in \overline{C}$ may be adjoined.

---

## 1.4 Adaptation of Liouville's Theorem to the EML Operator

### 1.4.1 The Uniform EML Differentiation Law
Every internal node of an EML tree has the form $N = \operatorname{eml}(L, R) = \exp(L) - \ln(R)$. Applying the derivation $D$ yields a **single universal differentiation rule**:

$$D\big(\operatorname{eml}(L, R)\big) = D(L)\,\exp(L) - \frac{D(R)}{R} = D(L)\,\operatorname{eml}(L, 1) - \frac{D(R)}{R}.$$

Observe the remarkable structural alignment with Liouville's equation $f = D(v_0) + \sum c_i \frac{D(u_i)}{u_i}$:
- **Right branches ($R$) directly produce Liouville logarithmic derivatives** $-\dfrac{D(R)}{R}$!
- **Left branches ($L$) produce exponential multipliers** $+D(L)\exp(L)$.

Consider what happens when we differentiate Odrzywołek's depth-3 logarithm template $\operatorname{LN}(u) = \operatorname{eml}(1, \operatorname{eml}(\operatorname{eml}(1, u), 1))$:
1. $A = \operatorname{eml}(1, u) \implies D(A) = 0 \cdot e^1 - \frac{D(u)}{u} = -\frac{D(u)}{u}$.
2. $B = \operatorname{eml}(A, 1) = e^A \implies D(B) = D(A) e^A = -\frac{D(u)}{u} B$.
3. $\operatorname{LN}(u) = \operatorname{eml}(1, B) \implies D(\operatorname{LN}(u)) = 0 - \frac{D(B)}{B} = +\frac{D(u)}{u}$.

Thus, the depth-3 EML macro $\operatorname{LN}(u)$ is an exact algebraic inverse to the logarithmic derivative operator $u \mapsto D(u)/u$ inside Liouville's formula.

### 1.4.2 Extracting the Differential Field $K(T_f)$ of an EML Tree
Given a well-defined EML tree $T_f$ (meaning no right child $R$ evaluates identically to $0$), we extract its associated differential field $K(T_f)$ recursively from leaves to root:
1. **Constant subtrees** (containing no `x` leaf, or whose dependence on `x` cancels identically such as $\operatorname{eml}(x, \operatorname{eml}(\operatorname{eml}(x, 1), 1)) \equiv 0$) evaluate to elements of the **EML constant subfield** $C_{\text{EML}} \subset \mathbb{C}$. Let $C = C(T_f)$ be the field generated over $\mathbb{Q}$ by all constant values occurring in $T_f$.
2. **Variable leaf `x`** generates $K_0 = C(x)$ with $D(x) = 1$.
3. **Bottom-up tower extraction:** After cancelling inverse pairs ($\exp(\ln u) \to u$, $\ln(\exp u) \to u$) and expanding sums in exponents ($\exp(a \pm \ln b) \to e^a b^{\pm 1}$):
   - Each remaining non-constant $\exp(L)$ whose exponent $L$ is not a $\mathbb{Q}$-linear combination of existing logarithm arguments (modulo constants) adjoins an exponential generator $\theta_k = \exp(L)$ (or an algebraic radical generator if $L = \frac{p}{q}\ln u$).
   - Each remaining non-constant $\ln(R)$ that is not already a linear combination of existing exponents/logarithms adjoins a logarithmic generator $\theta_k = \ln(R)$.

This produces a finite, well-defined differential tower:

$$K(T_f) = C(x)(\theta_1, \theta_2, \dots, \theta_n)$$

such that $f \in K(T_f)$ is a multivariate **polynomial or rational expression** in $(x, \theta_1, \dots, \theta_n)$!

> **Crucial EML Phenomenon:** Raw EML trees appear to be pure compositions without visible multiplication or division, *yet division hides inside two-level exp-log chains*:
> $$\operatorname{eml}(\operatorname{eml}(A, B), 1) = \exp(e^A - \ln B) = \frac{\exp(e^A)}{B}.$$
> Hence $f \in K(T_f)$ is genuinely a **rational function** (with denominators!) in the tower generators, not merely a polynomial.

### 1.4.3 Theorem 1.4 (EML-Adapted Liouville Theorem)
Let $T_f$ be a well-defined EML tree with canonical differential tower $K(T_f) = C(x)(\theta_1, \dots, \theta_n)$. Then $f$ admits an elementary antiderivative (and, when constants $\overline{C}$ are EML-constructible, an **EML-tree antiderivative** $T_F$) **if and only if** there exist:
- a rational function $v_0 \in K(T_f)$ in the **existing** sub-tree generators $(x, \theta_1, \dots, \theta_n)$,
- constants $c_1, \dots, c_m \in \overline{C}$, and
- rational functions $u_1, \dots, u_m \in (K(T_f) \cdot \overline{C})^\times$ in those **same** generators

such that:

$$T_F \equiv \operatorname{EML\_ENCODE}\!\left(v_0(x, \theta_1, \dots, \theta_n) + \sum_{i=1}^{m} c_i \, \operatorname{LN}\big(u_i(x, \theta_1, \dots, \theta_n)\big)\right),$$

where $\operatorname{LN}(u) = \operatorname{eml}(1, \operatorname{eml}(\operatorname{eml}(1, u), 1))$.

```mermaid
flowchart LR
    Tf["Raw EML Tree T_f"] --> Norm["Canonical Rewrite & Exp-Log Cancellation"]
    Norm --> Tower["Regular Differential Tower K = C(x)(θ_1, ..., θ_n)"]
    Tower --> Liouv{"Exists v_0 in K and c_i, u_i in K·C̄\nwith f = D(v_0) + Σ c_i D(u_i)/u_i ?"}
    Liouv -- "Yes" --> Antideriv["Elementary Antiderivative:\nF = v_0 + Σ c_i eml(1, eml(eml(1, u_i), 1))"]
    Liouv -- "No" --> NonElem["Provably Not Elementary Integrable\n(Liouville Obstruction Certificate)"]
```

### Key Consequences for an EML Integrator
1. **Exponential Depth Boundedness:** Let $\operatorname{expHeight}(K)$ be the maximum nesting depth of active exponential generators $\theta_j = \exp(\dots)$ in the normalized tower $K(T_f)$. Any elementary antiderivative $F$ satisfies:
   $$\operatorname{expHeight}\big(K(T_F)\big) = \operatorname{expHeight}\big(K(T_f)\big).$$
   *Search corollary:* You **never** need to search for antiderivatives containing $e^{e^x}$ when integrating an expression whose highest exponential is $e^x$, nor $e^x$ when integrating a rational/logarithmic function!
2. **Logarithmic Depth Increment $\le +1$:** Any new logarithm $\operatorname{LN}(u_i)$ in $T_F$ wraps an expression $u_i$ built purely from $(x, \theta_1, \dots, \theta_n)$ and sits at the **outermost additive level** multiplied only by a constant $c_i$.
3. **Why Brute-Force EML Tree Enumeration Alone Cannot Prove Non-Integrability:** Even a simple polynomial integral like $\int x\,dx = \frac{1}{2}x^2$ requires encoding multiplication, $2$, division, and squaring into nested `eml` gates (taking depth $\ge 6$ in pure `{1, x, eml}` syntax despite having tower height $0$ in $K_0 = \mathbb{Q}(x)$!). By lifting $T_f$ into its differential tower $K(T_f)$ first, Liouville's Theorem turns an infinite tree-search space into a **finite algebraic boundary** on polynomial degrees and denominator factors in $(x, \theta_1, \dots, \theta_n)$.

---

## 1.5 Three Worked EML Non-Integrability Proofs via Liouville's Theorem

### Example A: `eml(eml(x, 1), 1)` $= \exp(\exp(x))$ (Depth 2, Not Integrable)
1. **Tower construction:** $K_0 = \mathbb{C}(x)$, $K_1 = K_0(\theta_1)$ with $\theta_1 = \operatorname{eml}(x, 1) = e^x$ ($D(\theta_1) = \theta_1$), and $K_2 = K_1(\theta_2)$ with $\theta_2 = \operatorname{eml}(\theta_1, 1) = e^{\theta_1}$ ($D(\theta_2) = \theta_1 \theta_2$). Here $f = \theta_2 \in K_2$.
2. **Liouville equation in $K_2$:** Suppose $\theta_2 = D(v_0) + \sum c_i \frac{D(u_i)}{u_i}$ with $v_0, u_i \in K_1(\theta_2)$.
3. **Laurent / Polynomial reduction in $\theta_2$:** Because $D(\theta_2) = \theta_1 \theta_2$ is a multiple of $\theta_2$, for any polynomial $P(\theta_2) \in K_1[\theta_2]$ not divisible by $\theta_2$, $D(P)/P$ has degree $0$ in $\theta_2$ (a proper rational fraction + constant multiple of $\theta_1$), contributing **no $\theta_2^1$ term**! Similarly, poles in $v_0$ cannot cancel against $\theta_2^1$. Thus $v_0$ must contain a monomial $y_1(x, \theta_1)\,\theta_2^1$ with $y_1 \in K_1$ satisfying the **Risch Differential Equation (RDE)**:
   $$D\big(y_1 \theta_2\big) = \big(D(y_1) + \theta_1 y_1\big)\theta_2 = 1 \cdot \theta_2 \implies D(y_1) + \theta_1 y_1 = 1 \quad \text{in } K_1 = \mathbb{C}(x)(\theta_1).$$
4. **Contradiction in $K_1$:** Expand $y_1 \in \mathbb{C}(x)(\theta_1)$. Any pole of $y_1$ in $\theta_1$ (other than $\theta_1 = 0$) would shift order or stay uncancelled; writing $y_1 = \sum_{k=a}^{b} r_k(x)\theta_1^k$ with $r_b \neq 0$:
   - If $b \ge 0$, the highest-degree term of $D(y_1) + \theta_1 y_1$ is $r_b(x)\theta_1^{b+1}$ of degree $b + 1 \ge 1$, which cannot equal $1 = 1 \cdot \theta_1^0$ unless $r_b = 0$ (contradiction).
   - If $b < 0$, all terms have degree $\le 0$ and the $\theta_1^0$ coefficient comes only from $k = -1$: $\theta_1 \cdot (r_{-1}(x)\theta_1^{-1}) = r_{-1}(x)$, forcing $r_{-1}(x) = 1$; then at degree $-1$ we get $(r_{-1}' - r_{-1})\theta_1^{-1} + r_{-2}\theta_1^{-1} = -1 \cdot \theta_1^{-1} + r_{-2}\theta_1^{-1} = 0 \implies r_{-2} = 1$, and by induction $r_{-k} = (k-1)!$ for all $k \ge 1$ — an **infinite divergent series**, impossible for a rational function $y_1 \in \mathbb{C}(x)(\theta_1)$!
5. **Conclusion:** $\int \operatorname{eml}(\operatorname{eml}(x, 1), 1)\,dx$ is **not elementary**.

### Example B: `eml(eml(x, x), 1)` $= \exp(e^x - \ln x) = \dfrac{e^{e^x}}{x}$ (Depth 2, Not Integrable)
1. **Tower:** Same tower $K_2 = \mathbb{C}(x)(\theta_1, \theta_2)$ with $\theta_1 = e^x, \theta_2 = e^{\theta_1}$, and $f = \frac{1}{x}\theta_2$.
2. **RDE:** Liouville's Theorem requires $y_1 \in \mathbb{C}(x)(\theta_1)$ solving:
   $$D(y_1) + \theta_1 y_1 = \frac{1}{x}.$$
3. **Contradiction:** By the exact same highest-degree bound in $\theta_1$, $b \ge 0$ produces $\theta_1^{b+1}$ which cannot match $\frac{1}{x}\theta_1^0$, while $b < 0$ requires $r_{-1}(x) = \frac{1}{x}$ and then $r_{-k}$ never terminates because $D(x^{-1}) - x^{-1} = -x^{-2} - x^{-1} \neq 0$ (and inductively poles at $x=0$ grow to arbitrarily high order $-k$!).
4. **Contrast with `eml(eml(1, x), 1)` $= \exp(e - \ln x) = \dfrac{e^e}{x}$:** Replacing the inner left `x` leaf by `1` drops the tower to $K_0 = \mathbb{C}(x)$ where $f = e^e \frac{D(x)}{x}$ immediately matches Liouville's logarithmic sum ($v_0 = 0, c_1 = e^e, u_1 = x$), giving $F(x) = e^e \ln x$!

### Example C: `eml(1, eml(1, x))` $= e - \ln(e - \ln x)$ (Depth 2, Not Integrable)
1. **Tower:** $K_0 = \mathbb{C}(x)$, $K_1 = K_0(\theta_1)$ with $\theta_1 = \ln x$ ($D(\theta_1) = 1/x$), $K_2 = K_1(\theta_2)$ with $\theta_2 = \ln(e - \theta_1)$ ($D(\theta_2) = -\frac{1}{x(e - \theta_1)}$). Here $f = e - \theta_2$.
2. **Attempted Liouville representation:** Since $e$ integrates trivially to $ex$, $f$ is integrable iff $\theta_2 \in K_2$ is integrable. By Liouville's Theorem for a logarithmic extension $\theta_2$ of degree $1$, any antiderivative of $\theta_2$ must have $v_0 = a_1 \theta_2 + a_0$ with $a_1, a_0 \in K_1$ and $D(a_1) = 1$ (since $D(v_0) = D(a_1)\theta_2 + a_1 D(\theta_2) + D(a_0)$ must match $1 \cdot \theta_2$).
3. **Reduction to $K_1$:** In $K_1 = \mathbb{C}(x)(\theta_1)$, $D(a_1) = 1$ gives $a_1 = x + c$ for some constant $c \in \mathbb{C}$! Substituting $a_1 = x + c$ leaves the remainder in $K_1$:
   $$\theta_2 - D\big((x + c)\theta_2\big) = -(x + c) D(\theta_2) = \frac{x + c}{x(e - \theta_1)} = \frac{1 + c/x}{e - \ln x}.$$
4. **Obstruction in $K_1$:** Now $\frac{1 + c/x}{e - \theta_1} \in K_1$ has a simple pole at $\theta_1 = e$. By Liouville's Theorem over $K_0$, its integral can cancel that pole *only* via a logarithmic term $\tilde{c} \frac{D(e - \theta_1)}{e - \theta_1} = \frac{-\tilde{c}/x}{e - \theta_1}$ for a **constant** $\tilde{c} \in \mathbb{C}$. Equating numerators at $\theta_1 = e$ requires:
   $$1 + \frac{c}{x} = -\frac{\tilde{c}}{x} \implies 1 + \frac{c + \tilde{c}}{x} = 0 \quad \text{identically in } \mathbb{C}(x),$$
   which is impossible because $1 \neq 0$!
5. **Conclusion:** $\int (e - \ln(e - \ln x))\,dx$ is **provably not elementary integrable** for any choice of constants.
