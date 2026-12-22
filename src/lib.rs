pub mod algebraic;
pub mod ast;
pub mod dlx;
pub mod elementary;
pub mod eml;
pub mod num;
pub mod parser;
pub mod poly;
pub mod risch;
pub mod simplify;

use algebraic::{try_algebraic_integration, verify_on_real_domain};
use ast::Expr;
use dlx::synthesize_eml_dlx;
use elementary::{to_elementary_antiderivative, to_elementary_value};
use eml::EmlDag;
use parser::{parse_expr, InputFormat, ParseError};
use risch::{dissolve_expr, verify_decomposition_numerically, LiouvilleObstruction};
use simplify::{simplify_eml_dag, SimplifyError};

/// Complete, binary-decided integration report (plus `DomainError` only for malformed raw `eml(..., 0)` inputs).
#[derive(Clone, Debug)]
pub enum IntegrationReport {
    DomainError {
        message: String,
    },
    Integrable {
        input_expr: Expr,
        input_eml: String,
        input_eml_dag_gates: usize,
        input_eml_depth: usize,
        simplified_expr: Expr,
        antiderivative_expr: Expr,
        antiderivative_eml: String,
        antiderivative_eml_dag_gates: usize,
        antiderivative_eml_depth: usize,
        dlx_tiles_used: usize,
        verified: bool,
    },
    NotIntegrable {
        input_expr: Expr,
        input_eml: String,
        input_eml_dag_gates: usize,
        input_eml_depth: usize,
        simplified_expr: Expr,
        integrable_part_expr: Expr,
        integrable_part_eml: String,
        irreducible_kernel_expr: Expr,
        obstructions: Vec<LiouvilleObstruction>,
        verified: bool,
    },
}

impl IntegrationReport {
    pub fn is_integrable(&self) -> bool {
        matches!(self, IntegrationReport::Integrable { .. })
    }

    pub fn is_not_integrable(&self) -> bool {
        matches!(self, IntegrationReport::NotIntegrable { .. })
    }

    pub fn is_domain_error(&self) -> bool {
        matches!(self, IntegrationReport::DomainError { .. })
    }
}

/// Parse an expression in Mathematica, SymPy, or EML format and run the full 5-phase EML integration pipeline.
pub fn integrate_str(input: &str, format: InputFormat) -> Result<IntegrationReport, ParseError> {
    let expr = parse_expr(input, format)?;
    Ok(integrate_expr(&expr))
}

/// Run the full 5-phase EML symbolic integration pipeline on `expr`:
/// 1. Zero-safe compilation to hash-consed `EmlDag`
/// 2. 7-rule bottom-up EML simplification & `ln(0)` domain check
/// 3. Risch Structure Theorem regular differential tower extraction
/// 4. Recursive Quotient Dissolution (Hermite + Rothstein-Trager Resultant + RDE / Risch-Norman)
/// 5. Knuth's Dancing Links (DLX) minimal EML synthesis & derivative verification
pub fn integrate_expr(expr: &Expr) -> IntegrationReport {
    // Phase 1: Compile into hash-consed EML DAG
    let mut in_dag = EmlDag::new();
    let in_root = in_dag.compile_expr(expr);
    let in_eml_str = in_dag.format_eml(in_root, 24);
    let in_gates = in_dag.dag_gate_count(in_root);
    let in_depth = in_dag.depth(in_root);

    // Phase 2: 7-Rule Bottom-Up EML Simplification
    let simp = match simplify_eml_dag(&in_dag, in_root) {
        Ok(s) => s,
        Err(SimplifyError::DomainErrorLnZero { node }) => {
            return IntegrationReport::DomainError {
                message: format!(
                    "Malformed raw EML tree: right branch at DAG node #{} simplifies identically to 0 (ln(0) singularity)",
                    node
                ),
            };
        }
    };
    let simplified_expr = simp.to_expr();

    // Phases 3 & 4: Regular Differential Tower & Recursive Quotient Dissolution
    let decomp = dissolve_expr(&simplified_expr);

    // If pure transcendental tower hit an algebraic radical obstruction, run the Algebraic & Trig Rationalizer!
    if !decomp.residual_rat.is_zero() {
        if let Some(alg_anti) =
            try_algebraic_integration(expr).or_else(|| try_algebraic_integration(&simplified_expr))
        {
            let elem_anti = to_elementary_antiderivative(&alg_anti);
            let verified_alg = if verify_on_real_domain(expr, &elem_anti) {
                true
            } else {
                verify_on_real_domain(expr, &alg_anti)
            };
            let chosen_anti = if verify_on_real_domain(expr, &elem_anti) {
                elem_anti
            } else {
                alg_anti.clone()
            };
            if verified_alg {
                let elem_simp = to_elementary_value(&simplified_expr);
                let dlx_res = synthesize_eml_dlx(&chosen_anti);
                let anti_eml = dlx_res.dag.format_eml(dlx_res.root, 24);
                let anti_gates = dlx_res.dag.dag_gate_count(dlx_res.root);
                let anti_depth = dlx_res.dag.depth(dlx_res.root);
                return IntegrationReport::Integrable {
                    input_expr: expr.clone(),
                    input_eml: in_eml_str,
                    input_eml_dag_gates: in_gates,
                    input_eml_depth: in_depth,
                    simplified_expr: elem_simp,
                    antiderivative_expr: chosen_anti,
                    antiderivative_eml: anti_eml,
                    antiderivative_eml_dag_gates: anti_gates,
                    antiderivative_eml_depth: anti_depth,
                    dlx_tiles_used: dlx_res.tiles_selected,
                    verified: true,
                };
            }
        }
    }

    // Verify D(integrable_part) + residual == input
    let verified = verify_decomposition_numerically(
        &simplified_expr,
        &decomp.integrable_part,
        &decomp.residual_expr,
    );

    if decomp.residual_rat.is_zero() {
        let elem_anti = to_elementary_antiderivative(&decomp.integrable_part);
        let elem_simp = to_elementary_value(&simplified_expr);
        // Phase 5: DLX Minimal EML Synthesis of the exact antiderivative
        let dlx_res = synthesize_eml_dlx(&decomp.integrable_part);
        let anti_eml = dlx_res.dag.format_eml(dlx_res.root, 24);
        let anti_gates = dlx_res.dag.dag_gate_count(dlx_res.root);
        let anti_depth = dlx_res.dag.depth(dlx_res.root);
        let verified_elem = verified
            && verify_decomposition_numerically(&simplified_expr, &elem_anti, &Expr::zero());

        IntegrationReport::Integrable {
            input_expr: expr.clone(),
            input_eml: in_eml_str,
            input_eml_dag_gates: in_gates,
            input_eml_depth: in_depth,
            simplified_expr: elem_simp,
            antiderivative_expr: elem_anti,
            antiderivative_eml: anti_eml,
            antiderivative_eml_dag_gates: anti_gates,
            antiderivative_eml_depth: anti_depth,
            dlx_tiles_used: dlx_res.tiles_selected,
            verified: verified_elem,
        }
    } else {
        let elem_part = to_elementary_antiderivative(&decomp.integrable_part);
        let elem_res = to_elementary_value(&decomp.residual_expr);
        let elem_simp = to_elementary_value(&simplified_expr);
        let dlx_part = synthesize_eml_dlx(&decomp.integrable_part);
        let part_eml = dlx_part.dag.format_eml(dlx_part.root, 24);
        let obstructions = if decomp.obstructions.is_empty() {
            vec![LiouvilleObstruction::RdeNoSolution {
                generator: "tower".into(),
                mode: 1,
                equation: "residual != 0".into(),
                canonical_residual: elem_res.to_sympy(),
            }]
        } else {
            decomp.obstructions
        };

        IntegrationReport::NotIntegrable {
            input_expr: expr.clone(),
            input_eml: in_eml_str,
            input_eml_dag_gates: in_gates,
            input_eml_depth: in_depth,
            simplified_expr: elem_simp,
            integrable_part_expr: elem_part,
            integrable_part_eml: part_eml,
            irreducible_kernel_expr: elem_res,
            obstructions,
            verified,
        }
    }
}
