# 2. Decidability: Can We Always Output `Integrable` or `Not Integrable` Without `Unknown`?

A central architectural question for an EML symbolic integrator is:

> **Given an input EML tree $T$, is it mathematically possible to build a terminating algorithm whose output is strictly binary — either `ELEMENTARY_INTEGRABLE` (with antiderivative) or `NOT_ELEMENTARY_INTEGRABLE` — with no third `"unknown / undefined"` fallback?**

The exact answer is subtle and splits into **three sharply separated mathematical layers**:
1. **Input Well-Definedness (`DOMAIN_ERROR` vs. Valid Function):** An EML tree can divide by zero via $\ln(0)$ (e.g., $\operatorname{eml}(1, 0)$). Such a tree does *not define a function* and must be rejected as malformed/singular, just like $1/0$.
2. **Global Piecewise Real Interpretation vs. Differential-Algebraic Interpretation:** If piecewise branch-cut jumps (or $|x|$) are allowed across disconnected branch sheets, **Richardson's Theorem (1968)** makes elementary integrability **Turing undecidable**.
3. **Pure Analytic / Differential-Algebraic EML Trees ($T ::= 1 \mid x \mid \operatorname{eml}(T, T)$):** Over differential fields (local analytic germs), **Risch's Theorem (1969–1970)** gives a **complete, terminating two-outcome decision algorithm (`INTEGRABLE` vs. `NOT_INTEGRABLE`, never `UNKNOWN`) relative to a zero-equivalence oracle for EML constants** — and that constant oracle is **provably decidable assuming Schanuel's Conjecture** (Macintyre–Wilkie 1996; Richardson 1997), while remaining one of the deepest open problems in transcendental number theory without Schanuel's Conjecture.

Below we unpack every piece of this boundary so there are zero hidden assumptions before implementation.

---

## 2.1 First Boundary: Singular EML Trees That Do Not Define a Function

Unlike polynomial trees built from $\{1, x, +, \times\}$, the operator $\operatorname{eml}(u, v) = e^u - \ln v$ is **partial**: $\ln(0)$ is undefined everywhere.

Because $0$ itself is constructible as a depth-3 EML tree:

$$Z_1 = \operatorname{eml}\big(1, \operatorname{eml}(\operatorname{eml}(1, 1), 1)\big) = e - \ln(e^e) = 0,$$

and even as a **variable-containing** depth-3 EML tree whose $x$-dependence cancels identically:

$$Z_x = \operatorname{eml}\big(x, \operatorname{eml}(\operatorname{eml}(x, 1), 1)\big) = e^x - \ln\big(\exp(e^x)\big) \equiv 0 \quad (\text{for } |\operatorname{Im}(e^x)| < \pi),$$

starting at $k = 4$ internal `eml` nodes (depth 4), valid syntax generates **identically singular trees** such as:

$$\operatorname{eml}(1, Z_1) = e - \ln(0) \quad \text{and} \quad \operatorname{eml}(x, Z_x) = e^x - \ln(0).$$

- At $k = 0, 1, 2, 3$: **0** singular trees exist.
- At $k = 4$: **4** out of 448 trees hit $\ln(0)$ identically.
- At $k = 5$: **24** out of 2,688 trees hit $\ln(0)$ identically.

> **Distinction:** Returning `INVALID_FUNCTION (ln(0) singularity)` on $\operatorname{eml}(1, Z_1)$ is **not** failing to decide integrability of a function—there is *no function* $f(x)$ to integrate, identically to passing the string `"1 / 0"` to a rational-function integrator. The decidability question properly asks: **For every EML tree $T$ that defines a valid meromorphic/analytic function germ $f(x)$, can we strictly decide `INTEGRABLE` vs. `NOT_INTEGRABLE`?**

---

## 2.2 Why Zero-Equivalence Controls Integrability (The Reduction Lemma)

Every obstruction to deciding elementary integrability reduces directly to the **Zero-Equivalence Problem** (deciding whether an expression $E$ evaluates identically to $0$).

### Proposition 2.1 (Integrability $\Longrightarrow$ Zero-Equivalence)
Suppose we had an unconditional black-box algorithm $\mathcal{A}(T) \in \{\texttt{INTEGRABLE}, \texttt{NOT\_INTEGRABLE}\}$ for well-defined EML trees. Then we could decide whether *any* constant EML tree $T_c$ (or bounded analytic EML tree $E(x)$ independent of $e^{e^x}$) equals $0$ identically!

**Proof:** Given any constant EML tree $T_c$, construct the composite EML tree representing:

$$f_{T_c}(x) = T_c \cdot \exp(\exp(x)).$$

(Using the EML multiplication macro when $T_c \neq 0$, or even simpler, avoid $\ln(T_c)$ completely via addition/subtraction inside an exponential:
$$g_{T_c}(x) = \exp\big(T_c + e^x\big) - \exp(e^x) = \big(e^{T_c} - 1\big) e^{e^x},$$
which is **always well-defined** for *every* finite constant $T_c \in \mathbb{C}$, never taking $\ln(0)$ even when $T_c = 0$!).
- If $T_c = 0$ (or $T_c \in 2\pi i \mathbb{Z}$), then $e^{T_c} - 1 = 0$, so $g_{T_c}(x) \equiv 0$, whose integral is $0$ (**`INTEGRABLE`**).
- If $T_c \neq 0$, observe that because $e = \operatorname{eml}(1, 1)$ is transcendental ($e \notin \mathbb{Q}$), $T_c$ and $e \cdot T_c$ cannot both be nonzero integer multiples of $2\pi i$. Hence at least one of $c_1 = e^{T_c} - 1$ or $c_2 = e^{e T_c} - 1$ is a nonzero constant, making the corresponding function $g_{T_c}(x)$ or $g_{e T_c}(x)$ **provably `NOT_INTEGRABLE`** by Liouville's Theorem ([Document 1, Example A](file:///home/dev/.t3/projects/eml-integrator/doc/01-liouville-theorem-and-eml.md#L155-L163))!

Therefore:
$$\boxed{\text{Unconditional Two-Valued Integrability Decision} \iff \text{Zero-Equivalence Decision for EML Constants.}}$$

Notice how clean that $g_{T_c}(x)$ proof is: using both $g_{T_c}(x) = (e^{T_c} - 1)e^{e^x}$ and $g_{e \cdot T_c}(x) = (e^{e T_c} - 1)e^{e^x}$ avoids $\ln(0)$ altogether, so **every input tree is 100% nonsingular**, and both are elementary integrable **if and only if $T_c = 0$**!

---

## 2.3 Regime 1: Undecidability Under $|x|$ or Global Branch-Cut Arithmetic (Richardson's Theorem)

### Theorem 2.2 (Richardson, 1968)
Let $\mathcal{R}$ be the class of real-valued expressions generated from $\{x, \ln 2, \pi\}$, rational numbers, $+, -, \times$, $\exp(u)$, $\sin(u)$, and $|u|$. Then:
1. Deciding whether $E(x) \equiv 0$ for all $x \in \mathbb{R}$ is **Turing undecidable** (by encoding arbitrary Diophantine polynomial equations $P(n_1, \dots, n_k) = 0$ — Hilbert's Tenth Problem, proved undecidable by Matiyasevich in 1970 — into oscillatory $\sin(\pi x)$ wave packets bounded below using $|u|$).
2. Consequently, deciding whether $f(x) = E(x)\,e^{x^2}$ (or $E(x)\,e^{e^x}$) has an elementary antiderivative over $\mathbb{R}$ is **Turing undecidable**.

### How Does Richardson's Theorem Touch EML?
In pure EML syntax $T ::= 1 \mid x \mid \operatorname{eml}(T, T)$, there is **no explicit $|x|$ operator**. However, over $\mathbb{C}$ with the **principal branch** $\operatorname{Log} : \mathbb{C} \setminus \{0\} \to \{z : -\pi < \operatorname{Im}(z) \le \pi\}$:
- For real $x \neq 0$, $\exp\!\left(\frac{1}{2}\operatorname{Log}(x^2)\right) = |x|$!
- More generally, $\operatorname{Log}(\exp(w)) = w - 2\pi i \left\lfloor \frac{\operatorname{Im}(w) + \pi}{2\pi} \right\rfloor$ introduces a **discrete floor function** across horizontal branch-cut lines $\operatorname{Im}(w) = (2n+1)\pi$.

**Architectural takeaway:** If you define "equality of two EML functions" globally across branch cuts on all of $\mathbb{R}$ or $\mathbb{C}$ (allowing piecewise functions like $|x| - x$, which equals $0$ for $x > 0$ and $-2x$ for $x < 0$), zero-equivalence becomes undecidable. Instead, symbolic integration (Liouville / Risch theory) ALWAYS treats an expression as an **analytic function germ** on a connected open domain $U \subset \mathbb{C}$ (away from branch cuts and poles), i.e., as an element of a **differential field** $(K, D)$ where $K$ has no zero divisors ($a \cdot b = 0 \implies a = 0$ or $b = 0$, which fails for piecewise functions like $(|x| - x)(|x| + x) \equiv 0$!).

---

## 2.4 Regime 2: Pure Differential-Algebraic EML Trees (Risch's Theorem + Schanuel's Conjecture)

Once we work in the standard setting of differential algebra (analytic germs on an open domain $U \subset \mathbb{C}$, so $(K, D)$ is a true field), the situation transforms completely!

### Theorem 2.3 (Risch's Decision Theorem, 1969–1970; Bronstein 1990/2005)
Let $K = C(x)(\theta_1, \dots, \theta_n)$ be a **regular elementary differential tower** over a computable constant field $C$ (equipped with an effective zero-test $c \stackrel{?}{=} 0$ and polynomial factorization over $C$). Then for **any** $f \in K$, Risch's algorithm terminates in finitely many steps and outputs **strictly one of two results**:
1. **`INTEGRABLE(F)`**: An explicit elementary expression $F$ in an elementary extension of $K$ satisfying $D(F) = f$; OR
2. **`NOT_INTEGRABLE`**: A mathematically rigorous proof (via failure of Rothstein–Trager constant-root condition or degree/order contradiction in a Risch Differential Equation) that **no elementary extension $E \supseteq K$ with $\operatorname{Const}(E) = \overline{C}$ contains an antiderivative of $f$**.

There is **no third `"unknown"` state** inside Risch's algorithm once the regular tower $K$ is built!

### Where Does the Catch Live? Building the Regular Tower!
To pass a raw EML tree $T_f$ into Risch's algorithm, we must first convert $T_f$ into a **regular** tower $K = C(x)(\theta_1, \dots, \theta_n)$ where $\theta_1, \dots, \theta_n$ are genuinely **algebraically independent** over $C(x)$.

For example, suppose an EML tree constructs both $\theta_1 = e^x$, $\theta_2 = e^{2x}$, and $\theta_3 = e^{x + c}$. These are *not* independent: $\theta_2 = \theta_1^2$ and $\theta_3 = e^c \theta_1$! If you mistakenly treated $\theta_1$ and $\theta_2$ as independent variables, Risch's algorithm could falsely report `NOT_INTEGRABLE` on $D(\dots)$ when cancellation depended on $\theta_2 - \theta_1^2 = 0$.

How do we detect **all** hidden algebraic relations among nested $\exp$ and $\ln$ subtrees of $x$? That problem is solved completely by **Risch's Structure Theorem**!

### Theorem 2.4 (Risch's Structure Theorem, 1975 / Ax's Differential Schanuel Theorem, 1971)
Let $K_{k-1} = C(x)(\theta_1, \dots, \theta_{k-1})$ be a regular exp-log tower with Exponential set $E = \{j < k : \theta_j = \exp(u_j)\}$ and Logarithmic set $L = \{j < k : \theta_j = \ln(u_j)\}$.
1. A new candidate $\theta_k = \exp(u_k)$ ($u_k \in K_{k-1}$) is **algebraically dependent** on $K_{k-1}$ **if and only if** there exist rational numbers $q_j \in \mathbb{Q}$ ($j \in L$) and a **constant $c \in C$** such that:
   $$u_k = c + \sum_{j \in L} q_j \theta_j.$$
2. A new candidate $\theta_k = \ln(u_k)$ ($u_k \in K_{k-1}^\times$) is **algebraically dependent** on $K_{k-1}$ **if and only if** there exist rational numbers $q_j \in \mathbb{Q}$ ($j \in E$) and a **constant $c \in C$** such that:
   $$\theta_k = c + \sum_{j \in E} q_j u_j \qquad \Big(\text{equivalently, } u_k = \tilde{c} \prod_{j \in E} \theta_j^{q_j} \text{ with } \tilde{c} = e^c \in C^\times\Big).$$
   Differentiating eliminates the unknown constants completely:
   - $\theta_k = \exp(u_k)$ is algebraic over $K_{k-1}$ $\iff D(u_k) = \sum_{j \in L} q_j \frac{D(u_j)}{u_j}$ for some $q_j \in \mathbb{Q}$ (a **pure linear system over $\mathbb{Q}$ in $K_{k-1}$** to determine $q_j$, followed by testing the constant $c = u_k - \sum q_j \theta_j \in C$).
   - $\theta_k = \ln(u_k)$ lies in $K_{k-1}$ $\iff \frac{D(u_k)}{u_k} = \sum_{j \in E} q_j D(u_j)$ for some $q_j \in \mathbb{Q}$ (again a **pure linear system over $\mathbb{Q}$**, after which $u_k \prod_{j \in E} \theta_j^{-q_j} = \tilde{c} \in C^\times$ is automatically constant).

> **Why Risch's Structure Theorem Is Magical:**
> Deciding whether **any $x$-dependent** EML subexpression vanishes or is algebraically redundant reduces *entirely* to solving rational linear systems in $K_{k-1}$ PLUS deciding **whether a constant EML expression $c \in C_{\text{EML}}$ equals $0$**! (This follows from James Ax's 1971 *proven* Differential Schanuel Theorem for formal power series / functions of $x$, unlike numerical Schanuel's Conjecture which is only needed for *constants*!)

---

## 2.5 The Final Gatekeeper: Constant EML Trees and Schanuel's Conjecture

Let $\mathcal{C}_{\text{EML}}$ be the set of well-defined **constant EML trees** generated solely by `1` and `eml`:

$$T_c ::= 1 \;\mid\; \operatorname{eml}(T_c, T_c).$$

Examples in $\mathcal{C}_{\text{EML}}$ include $1, e, e - 1, 0, e^e, -1, 2, i\pi, \pi, i, e^\pi, \ln 2, \ln(\pi), \dots$ (the classical **exp-log constant ring**).

### Conjecture 2.5 (Schanuel's Conjecture, 1960s)
If $z_1, \dots, z_n \in \mathbb{C}$ are linearly independent over $\mathbb{Q}$, then the transcendence degree over $\mathbb{Q}$ of the field $\mathbb{Q}(z_1, \dots, z_n, e^{z_1}, \dots, e^{z_n})$ is at least $n$.

### Theorem 2.6 (Richardson 1997; Macintyre & Wilkie 1996; Shackell)
**Assuming Schanuel's Conjecture is true**, there exists a terminating, exact algorithm that decides for every constant tree $T_c \in \mathcal{C}_{\text{EML}}$ whether $T_c$ is well-defined and whether $T_c = 0$:
1. Express $T_c$ as a polynomial/rational expression in a $\mathbb{Q}$-linearly independent basis of numbers $z_1, \dots, z_n$ and their exponentials $e^{z_1}, \dots, e^{z_n}$ (using integer relation / algebraic reduction steps).
2. Compute a nonzero resultant / minimal polynomial bound from Schanuel's transcendence degree inequality $\operatorname{tr.deg} \ge n$, or refine precision interval arithmetic ($2^{-B}$ bits for $B = 1, 2, 4, 8, \dots$):
   - If $T_c \neq 0$, interval arithmetic **is guaranteed to terminate** at a finite precision $B$ where $0 \notin [T_c - 2^{-B}, T_c + 2^{-B}]$, proving $T_c \neq 0$ **unconditionally** (without needing Schanuel's Conjecture!).
   - If $T_c = 0$, Schanuel's Conjecture implies that $T_c$ vanishes **solely due to standard algebraic exp-log identities** ($\exp(a+b) = \exp(a)\exp(b)$, $\exp(\ln a) = a$, $\exp(2\pi i k) = 1$), so systematic algebraic proof search **is guaranteed to terminate** with a formal algebraic proof that $T_c = 0$ (again **unconditionally valid** once found!).

Read that parallel two-process result carefully (**Richardson's Semi-Decision Duality**):
- **Process 1 (Certified Ball Arithmetic, e.g. Arb-style intervals):** Searches for $0 \notin \operatorname{Interval}(T_c, B)$ as precision $B \to \infty$. Whenever $T_c \neq 0$, Process 1 **always halts unconditionally** with an airtight proof of $T_c \neq 0$!
- **Process 2 (Algebraic Exp-Log Identity Prover over $\mathbb{Q}(i, \pi)$ + Tower Polynomials):** Searches for an algebraic derivation of $T_c = 0$ from field axioms, $\exp(u+v)=\exp(u)\exp(v)$, and $e^{i\pi} = -1$. If Schanuel's Conjecture holds in mathematics, *every* true identity $T_c = 0$ in $\mathcal{C}_{\text{EML}}$ is algebraically provable, so Process 2 **always halts** when $T_c = 0$, producing an **unconditionally sound certificate** of $T_c = 0$!

> **Remarkable Consequence:** If Schanuel's Conjecture is true in nature (even without us possessing a proof of Schanuel's Conjecture!), running Process 1 and Process 2 in parallel **terminates on 100% of inputs and outputs an unconditionally proven, mathematically certified answer (`INTEGRABLE` or `NOT_INTEGRABLE`) — with ZERO `UNKNOWN` outputs!** The *only* way that algorithm could ever fail to halt is if an input constant tree $T_c$ happened to be an explicit **counterexample to Schanuel's Conjecture**!

---

## 2.6 Summary Table for `eml-integrator` Design

| Setting / Class of Inputs | Strict 2-Outcome Decision (`INTEGRABLE` vs `NOT_INTEGRABLE`) Possible? | Reason / Theorem |
| :--- | :--- | :--- |
| Raw syntax including $\operatorname{eml}(A, 0)$ | **3 outcomes required**: `INVALID_DOMAIN` ($\ln 0$), `INTEGRABLE`, `NOT_INTEGRABLE` | $\operatorname{eml}(A, 0) = e^A - \ln(0)$ does not define a function (appears at $k \ge 4$). |
| Piecewise real evaluation across branch cuts / with $\|x\|$ | **No** (Turing Undecidable) | **Richardson's Theorem (1968)** via Hilbert's 10th Problem. |
| Analytic germs of pure EML trees with algebraic/rational constants + $e, \pi, i$ of bounded tower rank | **Yes — Unconditionally Decidable** | Lindemann–Weierstrass ($\pi$, $e^a$), Baker's Theorem (linear forms in logs), Ax's Theorem (1971), and **Risch's Algorithm (1969–1970)**. |
| Arbitrary-depth pure EML trees $T ::= 1 \mid x \mid \operatorname{eml}(T, T)$ as analytic germs | **Yes (assuming Schanuel's Conjecture holds)**; unconditionally certified whenever it halts | **Risch Structure Theorem + Richardson (1997) / Macintyre–Wilkie (1996)** parallel interval + algebraic prover. |

### Practical Contract for `eml-integrator`
In `eml-integrator`, we should adopt the **Analytic Germ / Differential Field** semantics on a connected domain (e.g., $x > x_0$ or an open ball $U \subset \mathbb{C}$) and return:
1. `DomainError` if and only if a right child simplifies identically to $0$ ($\ln 0$);
2. `Integrable { antiderivative_tower, antiderivative_eml_tree }` when Risch / Liouville succeeds;
3. `NotIntegrable { integrable_part, irreducible_residual, liouville_obstruction }` when Risch / Liouville proves no elementary antiderivative exists.
