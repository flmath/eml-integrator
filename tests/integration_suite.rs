use eml_integrator::ast::Expr;
use eml_integrator::dlx::synthesize_eml_dlx;
use eml_integrator::elementary::to_elementary;
use eml_integrator::eml::{EmlDag, NodeId};
use eml_integrator::num::Complex64;
use eml_integrator::parser::{parse_expr, InputFormat};
use eml_integrator::simplify::simplify_eml_dag;
use eml_integrator::{integrate_expr, integrate_str, IntegrationReport};

fn gen_trees_by_depth(max_d: usize) -> Vec<Expr> {
    let mut cur = vec![Expr::one(), Expr::Var];
    for d in 1..=max_d {
        let prev = cur.clone();
        for l in &prev {
            for r in &prev {
                if expr_eml_depth(l) < d - 1 && expr_eml_depth(r) < d - 1 {
                    continue;
                }
                cur.push(Expr::Eml(Box::new(l.clone()), Box::new(r.clone())));
            }
        }
    }
    cur
}

fn expr_eml_depth(e: &Expr) -> usize {
    match e {
        Expr::Eml(l, r) => 1 + expr_eml_depth(l).max(expr_eml_depth(r)),
        _ => 0,
    }
}

fn gen_trees_by_size(max_k: usize) -> Vec<Vec<Expr>> {
    let mut by_k = vec![vec![Expr::one(), Expr::Var]];
    for k in 1..=max_k {
        let mut level = Vec::new();
        for i in 0..k {
            let j = k - 1 - i;
            for l in &by_k[i] {
                for r in &by_k[j] {
                    level.push(Expr::Eml(Box::new(l.clone()), Box::new(r.clone())));
                }
            }
        }
        by_k.push(level);
    }
    by_k
}

#[test]
fn test_exhaustive_depth_le_2_catalog_all_38_trees() {
    // Matches Table 4.2 in doc/04-eml-trees-up-to-depth-5.md:
    // Total 38 trees -> exactly 18 ELEMENTARY_INTEGRABLE and 20 NOT_ELEMENTARY_INTEGRABLE!
    let trees = gen_trees_by_depth(2);
    assert_eq!(trees.len(), 38);

    let mut integrable_count = 0usize;
    let mut not_integrable_count = 0usize;

    for t in &trees {
        let report = integrate_expr(t);
        match &report {
            IntegrationReport::DomainError { message } => {
                panic!("Unexpected DomainError at depth <= 2 for {}: {}", t, message);
            }
            IntegrationReport::Integrable { verified, .. } => {
                assert!(*verified, "Derivative verification failed for integrable {}", t);
                integrable_count += 1;
            }
            IntegrationReport::NotIntegrable { verified, obstructions, .. } => {
                assert!(*verified, "Decomposition verification failed for non-integrable {}", t);
                assert!(!obstructions.is_empty(), "Missing obstruction certificate for {}", t);
                not_integrable_count += 1;
            }
        }
    }

    assert_eq!(integrable_count, 18, "Expected 18 integrable trees at depth <= 2");
    assert_eq!(not_integrable_count, 20, "Expected 20 non-integrable trees at depth <= 2");
}

#[test]
fn test_exhaustive_size_k3_all_80_trees_and_k4_singularities() {
    // Matches Section 4.1B & 4.3 in doc/04-eml-trees-up-to-depth-5.md:
    // At k = 3: 80 raw trees -> 0 domain errors, 24 raw integrable trees (22 unique + 2 universal collapses), 56 non-integrable!
    let by_k = gen_trees_by_size(4);
    assert_eq!(by_k[3].len(), 80);
    assert_eq!(by_k[4].len(), 448);

    let mut k3_int = 0usize;
    let mut k3_non = 0usize;
    for t in &by_k[3] {
        match integrate_expr(t) {
            IntegrationReport::DomainError { message } => {
                panic!("Unexpected DomainError at k=3 for {}: {}", t, message);
            }
            IntegrationReport::Integrable { verified, .. } => {
                assert!(verified, "Failed verification on integrable k=3 tree {}", t);
                k3_int += 1;
            }
            IntegrationReport::NotIntegrable { verified, .. } => {
                assert!(verified, "Failed verification on non-integrable k=3 tree {}", t);
                k3_non += 1;
            }
        }
    }
    assert_eq!(k3_int, 24);
    assert_eq!(k3_non, 56);

    // At k = 4: exactly 4 raw trees hit ln(0) DomainError!
    let mut k4_domain_errors = 0usize;
    for t in &by_k[4] {
        let mut dag = EmlDag::new();
        let root: NodeId = dag.compile_expr(t);
        if simplify_eml_dag(&dag, root).is_err() {
            k4_domain_errors += 1;
        }
    }
    assert_eq!(k4_domain_errors, 4);
}

#[test]
fn test_all_15_depth_5_atlas_benchmarks() {
    // Every single entry from Table 4.5 of doc/04-eml-trees-up-to-depth-5.md!
    let z1 = "eml(1, eml(eml(1, 1), 1))";
    let lnx = "eml(1, eml(eml(1, x), 1))";
    let expand = |s: &str| s.replace("Z_1", z1).replace("LN_X", lnx);

    let cases: &[(&str, bool)] = &[
        ("eml(1, eml(Z_1, 1))", true),                                                  // e (collapses d=5 -> d=1)
        ("eml(Z_1, eml(Z_1, eml(eml(1, 1), 1)))", true),                                // 1 - ln(e-1) - i*pi
        ("eml(eml(1, eml(eml(1, eml(1, x)), 1)), eml(eml(1, 1), 1))", true),            // -ln(x)
        ("eml(eml(Z_1, x), 1)", true),                                                  // e / x
        ("eml(eml(Z_1, eml(eml(1, x), 1)), 1)", true),                                  // e^(1-e) * x
        ("eml(eml(LN_X, eml(eml(1, eml(x, 1)), 1)), 1)", true),                         // e^(2x - e)
        ("eml(1, eml(Z_1, eml(x, 1)))", true),                                          // e - ln(1 - x)
        ("eml(eml(LN_X, eml(eml(1, x), 1)), 1)", true),                                 // e^(-e) * x * e^x
        ("eml(eml(LN_X, x), 1)", false),                                                // e^x / x (Ei(x))
        ("eml(eml(Z_1, LN_X), 1)", false),                                              // e / ln(x) (e * li(x))
        ("eml(eml(LN_X, LN_X), 1)", false),                                             // e^x / ln(x)
        ("eml(Z_1, eml(Z_1, eml(eml(x, 1), 1)))", false),                               // 1 - ln(1 - e^x) (Li_2)
        ("eml(eml(LN_X, eml(eml(x, 1), 1)), 1)", true),                                 // exp(x - e^x) -> -exp(-e^x)
        ("eml(eml(LN_X, eml(eml(x, eml(x, 1)), 1)), 1)", true),                         // exp(2x - e^x) -> -(e^x + 1)*exp(-e^x)
        ("eml(eml(Z_1, eml(eml(x, 1), 1)), 1)", false),                                 // exp(1 - e^x) -> not integrable
    ];

    for (raw_tpl, expect_integrable) in cases {
        let eml_code = expand(raw_tpl);
        let parsed = parse_expr(&eml_code, InputFormat::Eml).unwrap();
        assert_eq!(expr_eml_depth(&parsed), 5, "Expected exact depth 5 for {}", raw_tpl);

        let report = integrate_str(&eml_code, InputFormat::Eml).unwrap();
        assert_eq!(
            report.is_integrable(),
            *expect_integrable,
            "Integrability mismatch on {}: got {:?}",
            raw_tpl,
            report
        );
    }
}

#[test]
fn test_mathematica_and_sympy_dialects_and_cancellations() {
    let mma_integrable = [
        "x Exp[x]",
        "2 x + 3 x^2",
        "1 / (x^2 + 1)",
        "1 / (x^2 - 2)",
        "1 / (Exp[x] + 1)",
        "Sin[x]^2",
        "Cos[x]",
        "Plus[Times[2, x], Power[E, x]]",
        "1 / (x Log[x])",
        "Sqrt[x]",
        "Exp[Sqrt[x]]",
        "1 / Sqrt[1 - x^2]",
        "1 / Sqrt[1 + x^2]",
        "(1 - 2 x^2) Exp[-x^2]",
    ];
    for src in mma_integrable {
        let rep = integrate_str(src, InputFormat::Mathematica).unwrap();
        match rep {
            IntegrationReport::Integrable { verified, .. } => {
                assert!(verified, "Verification failed for Mathematica input `{}`", src);
            }
            other => panic!("Expected Mathematica `{}` to be integrable, got {:?}", src, other),
        }
    }

    let sympy_integrable = [
        "-x",                                     // zero-safe negation!
        "0 * exp(exp(x))",                        // zero-folding!
        "Rational(3, 4) * x**3 - x",
        "1/log(x) - 1/log(x)**2",                 // cancelling li(x) residuals!
        "exp(x)/x - exp(x)/x**2",                 // cancelling Ei(x) residuals!
        "exp(exp(x)) + x*exp(x)*exp(exp(x))",     // cancelling super-exponential residuals!
        "sp.sin(x) * sp.cos(x)",
        "log(x, 10)",
    ];
    for src in sympy_integrable {
        let rep = integrate_str(src, InputFormat::SymPy).unwrap();
        match rep {
            IntegrationReport::Integrable { verified, .. } => {
                assert!(verified, "Verification failed for SymPy input `{}`", src);
            }
            other => panic!("Expected SymPy `{}` to be integrable, got {:?}", src, other),
        }
    }

    let non_integrable = [
        ("Exp[-x^2]", InputFormat::Mathematica),
        ("(2 - 2 x^2) Exp[-x^2]", InputFormat::Mathematica),
        ("1 / Sqrt[1 - x^4]", InputFormat::Mathematica),
        ("exp(x) / x", InputFormat::SymPy),
        ("1 / log(x)", InputFormat::SymPy),
        ("log(log(x))", InputFormat::SymPy),
    ];
    for (src, fmt) in non_integrable {
        let rep = integrate_str(src, fmt).unwrap();
        match rep {
            IntegrationReport::NotIntegrable { verified, obstructions, .. } => {
                assert!(verified, "Verification failed on non-integrable `{}`", src);
                assert!(!obstructions.is_empty());
            }
            other => panic!("Expected `{}` to be NOT integrable, got {:?}", src, other),
        }
    }
}

#[test]
fn test_dlx_exact_cover_tiling_optimality() {
    // 1. `exp(x) - log(x)` should tile into ONE single `eml(x, x)` gate (cost 1 instead of naive 9)!
    let e1 = parse_expr("exp(x) - log(x)", InputFormat::SymPy).unwrap();
    let r1 = synthesize_eml_dlx(&e1);
    assert_eq!(r1.dag.dag_gate_count(r1.root), 1);
    assert_eq!(r1.dag.format_eml(r1.root, 10), "eml(x, x)");

    // 2. `exp(exp(x)) / x` should tile into TWO gates `eml(eml(x, x), 1)` via 4-op ExpDivEml tile!
    let e2 = parse_expr("exp(exp(x)) / x", InputFormat::SymPy).unwrap();
    let r2 = synthesize_eml_dlx(&e2);
    assert_eq!(r2.dag.dag_gate_count(r2.root), 2);
    assert_eq!(r2.dag.format_eml(r2.root, 10), "eml(eml(x, x), 1)");

    // Verify numerical equivalence of synthesized EML tree
    let z = Complex64::new(1.4, 0.3);
    let v_orig = e2.eval_complex(z).unwrap();
    let v_eml = r2.dag.eval_complex(r2.root, z).unwrap();
    assert!(v_orig.sub(v_eml).norm() < 1e-12);

    // 3. `Expr::Pow` recursive DLX tiling (no silent orphan-column fallback!):
    //    `(exp(x) - log(x))**2` tiles `exp(x) - log(x)` to 1-gate `eml(x, x)` and squares it in strictly fewer gates than naive `compile_expr`.
    let e3 = parse_expr("(exp(x) - log(x))**2", InputFormat::SymPy).unwrap();
    let r3 = synthesize_eml_dlx(&e3);
    let mut naive3 = EmlDag::new();
    let n3_root = naive3.compile_expr(&e3);
    assert!(
        r3.dag.dag_gate_count(r3.root) < naive3.dag_gate_count(n3_root),
        "Expected DLX on Pow `{}` ({} gates) < naive ({} gates)",
        e3,
        r3.dag.dag_gate_count(r3.root),
        naive3.dag_gate_count(n3_root)
    );
    assert!(e3.eval_complex(z).unwrap().sub(r3.dag.eval_complex(r3.root, z).unwrap()).norm() < 1e-11);

    // 4. Commutative `Add` DLX Exact-Cover pairing across arbitrary summand permutations:
    //    `-log(x) + 1 + exp(x) - log(x**2) + E` pairs `(exp(x), -log(x)) -> eml(x, x)` and `(E, -log(x^2)) -> eml(1, x^2)`!
    let e4 = parse_expr("-log(x) + 1 + exp(x) - log(x**2) + E", InputFormat::SymPy).unwrap();
    let r4 = synthesize_eml_dlx(&e4);
    let mut naive4 = EmlDag::new();
    let n4_root = naive4.compile_expr(&e4);
    assert!(
        r4.dag.dag_gate_count(r4.root) < naive4.dag_gate_count(n4_root),
        "Expected commutative DLX Add pairing ({} gates) < naive ({} gates)",
        r4.dag.dag_gate_count(r4.root),
        naive4.dag_gate_count(n4_root)
    );
    assert!(e4.eval_complex(z).unwrap().sub(r4.dag.eval_complex(r4.root, z).unwrap()).norm() < 1e-11);

    // 5. Large >100-op expression with repeated subtrees (CSE memoization + compositional DLX without 96-op bailout):
    let big_src = "((exp(x) - log(x))**3 + exp(exp(x))/x) / (1 + (exp(x) - log(x))**2) + (E - log(1 + (exp(x) - log(x))**2)) - (1 - log(x + (exp(x) - log(x))**2))";
    let e5 = parse_expr(big_src, InputFormat::SymPy).unwrap();
    let r5 = synthesize_eml_dlx(&e5);
    let mut naive5 = EmlDag::new();
    let n5_root = naive5.compile_expr(&e5);
    assert!(
        r5.dag.dag_gate_count(r5.root) < naive5.dag_gate_count(n5_root),
        "Expected compositional + CSE DLX ({} gates) < naive ({} gates)",
        r5.dag.dag_gate_count(r5.root),
        naive5.dag_gate_count(n5_root)
    );
    // Verify pointwise equivalence on both real `x = 1.4` and complex neighborhood `z = 1.4 + 0.05i`
    for z_pt in [Complex64::new(1.4, 0.0), Complex64::new(1.4, 0.01)] {
        let vo = e5.eval_complex(z_pt).unwrap();
        let vd = r5.dag.eval_complex(r5.root, z_pt).unwrap();
        assert!(
            vo.sub(vd).norm() < 1e-10,
            "e5 mismatch at {:?}: orig={:?}, dlx={:?}",
            z_pt,
            vo,
            vd
        );
    }

    // 6. Strip-safe complex subtraction in DLX `SubGeneral` (`|Im| > pi` does NOT wrap modulo `2*pi*i`!):
    let e6 = parse_expr("Log[4*I*(x + 1)^2 - 1] + Sqrt[-4 - 4*I]*x", InputFormat::Mathematica).unwrap();
    let r6 = synthesize_eml_dlx(&e6);
    let z6 = Complex64::new(0.41, 1e-5);
    let v6_orig = e6.eval_complex(z6).unwrap();
    let v6_dlx = r6.dag.eval_complex(r6.root, z6).unwrap();
    assert!(
        v6_orig.sub(v6_dlx).norm() < 1e-10,
        "Strip-safe DLX mismatch on |Im| > pi: orig={:?}, dlx={:?}",
        v6_orig,
        v6_dlx
    );
}

#[test]
fn test_elementary_back_simplification() {
    // 1. `Sin[x]^2` should simplify back to real `Sin[2*x]` + linear term (no `Exp[I*x]` or `I`)!
    match integrate_str("Sin[x]^2", InputFormat::Mathematica).unwrap() {
        IntegrationReport::Integrable { antiderivative_expr, verified, .. } => {
            assert!(verified);
            let mma = antiderivative_expr.to_mathematica();
            assert!(mma.contains("Sin[2*x]"), "Expected Sin[2*x] in `{}`", mma);
            assert!(!mma.contains("Exp["), "Unexpected complex Exp in `{}`", mma);
        }
        other => panic!("Expected integrable, got {:?}", other),
    }

    // 2. `1 / (x^2 + 1)` should simplify conjugate complex logs back to `ArcTan[x]`!
    match integrate_str("1 / (x^2 + 1)", InputFormat::Mathematica).unwrap() {
        IntegrationReport::Integrable { antiderivative_expr, verified, .. } => {
            assert!(verified);
            assert_eq!(antiderivative_expr.to_mathematica(), "ArcTan[x]");
        }
        other => panic!("Expected ArcTan[x], got {:?}", other),
    }

    // 3. Direct `to_elementary` check on `-I * Log[I*x + Sqrt[1 - x^2]]` -> `ArcSin[x]`
    let raw_asin = parse_expr("-I * Log[I*x + (1 - x^2)^(1/2)]", InputFormat::Mathematica).unwrap();
    assert_eq!(to_elementary(&raw_asin).to_mathematica(), "ArcSin[x]");
}
