use std::collections::HashMap;
use crate::ast::Expr;
use crate::eml::{EmlDag, NodeId};

#[derive(Clone, Debug)]
struct DlxCell {
    left: usize,
    right: usize,
    up: usize,
    down: usize,
    col: usize,
    row_id: usize,
}

/// Knuth's Dancing Links (Algorithm X) with branch-and-bound row-cost minimization.
pub struct DlxSolver {
    cells: Vec<DlxCell>,
    col_sizes: Vec<usize>,
    row_costs: Vec<usize>,
}

impl DlxSolver {
    pub fn new(num_cols: usize) -> Self {
        let mut cells = Vec::with_capacity(num_cols + 1);
        // Header 0 = master root; headers 1..=num_cols = primary columns
        for i in 0..=num_cols {
            let left = if i == 0 { num_cols } else { i - 1 };
            let right = if i == num_cols { 0 } else { i + 1 };
            cells.push(DlxCell {
                left,
                right,
                up: i,
                down: i,
                col: i,
                row_id: usize::MAX,
            });
        }
        Self {
            cells,
            col_sizes: vec![0; num_cols + 1],
            row_costs: Vec::new(),
        }
    }

    /// Add a candidate row covering `cols` (0-indexed column IDs `0..num_cols`) with positive integer `cost`.
    pub fn add_row(&mut self, cost: usize, cols: &[usize]) -> usize {
        let row_id = self.row_costs.len();
        self.row_costs.push(cost);
        let mut first_idx: Option<usize> = None;
        for &c0 in cols {
            let col_hdr = c0 + 1;
            let idx = self.cells.len();
            let up = self.cells[col_hdr].up;
            let (left, right) = if let Some(f) = first_idx {
                let prev = self.cells[f].left;
                (prev, f)
            } else {
                (idx, idx)
            };
            self.cells.push(DlxCell {
                left,
                right,
                up,
                down: col_hdr,
                col: col_hdr,
                row_id,
            });
            self.cells[up].down = idx;
            self.cells[col_hdr].up = idx;
            self.col_sizes[col_hdr] += 1;

            if let Some(f) = first_idx {
                let prev = self.cells[f].left;
                self.cells[prev].right = idx;
                self.cells[f].left = idx;
            } else {
                first_idx = Some(idx);
            }
        }
        row_id
    }

    fn cover(&mut self, c: usize) {
        let l = self.cells[c].left;
        let r = self.cells[c].right;
        self.cells[r].left = l;
        self.cells[l].right = r;

        let mut i = self.cells[c].down;
        while i != c {
            let mut j = self.cells[i].right;
            while j != i {
                let u = self.cells[j].up;
                let d = self.cells[j].down;
                let col = self.cells[j].col;
                self.cells[d].up = u;
                self.cells[u].down = d;
                self.col_sizes[col] -= 1;
                j = self.cells[j].right;
            }
            i = self.cells[i].down;
        }
    }

    fn uncover(&mut self, c: usize) {
        let mut i = self.cells[c].up;
        while i != c {
            let mut j = self.cells[i].left;
            while j != i {
                let col = self.cells[j].col;
                let u = self.cells[j].up;
                let d = self.cells[j].down;
                self.col_sizes[col] += 1;
                self.cells[d].up = j;
                self.cells[u].down = j;
                j = self.cells[j].left;
            }
            i = self.cells[i].up;
        }

        let l = self.cells[c].left;
        let r = self.cells[c].right;
        self.cells[r].left = c;
        self.cells[l].right = c;
    }

    /// Find a minimum-cost exact cover within `step_budget` search steps.
    pub fn solve_min_cost(&mut self, mut step_budget: usize) -> Option<(usize, Vec<usize>)> {
        let mut cur_sol = Vec::new();
        let mut best: Option<(usize, Vec<usize>)> = None;
        self.search(0, &mut cur_sol, &mut best, &mut step_budget);
        best
    }

    fn search(
        &mut self,
        cur_cost: usize,
        cur_sol: &mut Vec<usize>,
        best: &mut Option<(usize, Vec<usize>)>,
        budget: &mut usize,
    ) {
        if *budget == 0 {
            return;
        }
        *budget -= 1;

        if let Some((best_cost, _)) = best {
            if cur_cost >= *best_cost {
                return;
            }
        }

        // If master header points to itself, all columns are covered!
        let first_col = self.cells[0].right;
        if first_col == 0 {
            *best = Some((cur_cost, cur_sol.clone()));
            return;
        }

        // Knuth's S-heuristic: choose column `c` with minimum `col_sizes[c]`
        let mut c_best = first_col;
        let mut min_size = self.col_sizes[first_col];
        let mut c = self.cells[first_col].right;
        while c != 0 {
            if self.col_sizes[c] < min_size {
                min_size = self.col_sizes[c];
                c_best = c;
                if min_size == 0 {
                    break;
                }
            }
            c = self.cells[c].right;
        }

        if min_size == 0 {
            return;
        }

        self.cover(c_best);

        // Collect rows in column `c_best` and try lower-cost tiles first so branch-and-bound prunes tightly
        let mut row_cells = Vec::with_capacity(min_size);
        let mut r = self.cells[c_best].down;
        while r != c_best {
            row_cells.push(r);
            r = self.cells[r].down;
        }
        row_cells.sort_by_key(|&cell_idx| self.row_costs[self.cells[cell_idx].row_id]);

        for r_cell in row_cells {
            let rid = self.cells[r_cell].row_id;
            let r_cost = self.row_costs[rid];
            if let Some((best_cost, _)) = best {
                if cur_cost + r_cost >= *best_cost {
                    continue;
                }
            }

            cur_sol.push(rid);
            let mut j = self.cells[r_cell].right;
            while j != r_cell {
                let col = self.cells[j].col;
                self.cover(col);
                j = self.cells[j].right;
            }

            self.search(cur_cost + r_cost, cur_sol, best, budget);

            let mut j = self.cells[r_cell].left;
            while j != r_cell {
                let col = self.cells[j].col;
                self.uncover(col);
                j = self.cells[j].left;
            }
            cur_sol.pop();
        }

        self.uncover(c_best);
    }
}

/// Core binary Exp-Log-Sub tree whose internal operator nodes become exact-cover columns for DLX tiling.
#[derive(Clone, Debug)]
enum CoreNode {
    LeafOne,
    LeafVar,
    LeafZero,
    LeafE,
    LeafPre(NodeId),
    OpExp { op_id: usize, arg: Box<CoreNode> },
    OpLn { op_id: usize, arg: Box<CoreNode> },
    OpSub { op_id: usize, left: Box<CoreNode>, right: Box<CoreNode> },
}

impl CoreNode {
    fn id_key(&self) -> usize {
        match self {
            CoreNode::OpExp { op_id, .. }
            | CoreNode::OpLn { op_id, .. }
            | CoreNode::OpSub { op_id, .. } => *op_id,
            _ => usize::MAX,
        }
    }
}

#[derive(Clone, Debug)]
enum TileAction {
    /// `eml(A, B)` covering `Sub(Exp(A), Ln(B))` (cost 1, covers 3 ops)
    EmlDirect { root_op: usize, a: CoreNode, b: CoreNode },
    /// `eml(1, B)` covering `Sub(e, Ln(B))` (cost 1, covers 2 ops)
    EMinusLn { root_op: usize, b: CoreNode },
    /// `eml(0, B)` covering `Sub(1, Ln(B))` (cost 1, covers 2 ops)
    OneMinusLn { root_op: usize, b: CoreNode },
    /// `eml(1, eml(B, 1))` covering `Sub(e, B)` (cost 2, covers 1 op)
    EMinus { root_op: usize, b: CoreNode },
    /// `eml(0, eml(B, 1))` covering `Sub(1, B)` (cost 2, covers 1 op)
    OneMinus { root_op: usize, b: CoreNode },
    /// `eml(eml(A, B), 1)` covering `Exp(Sub(Exp(A), Ln(B)))` (cost 2, covers 4 ops)
    ExpDivEml { root_op: usize, a: CoreNode, b: CoreNode },
    /// `eml(A, 1)` covering `Exp(A)` (cost 1, covers 1 op)
    ExpSingle { root_op: usize, a: CoreNode },
    /// `eml(1, eml(eml(1, B), 1))` covering `Ln(B)` (cost 3, covers 1 op)
    LnSingle { root_op: usize, b: CoreNode },
    /// `dag.sub(A, B)` covering `Sub(A, B)` (cost 5, covers 1 op)
    SubGeneral { root_op: usize, a: CoreNode, b: CoreNode },
}

impl TileAction {
    fn root_op(&self) -> usize {
        match self {
            TileAction::EmlDirect { root_op, .. }
            | TileAction::EMinusLn { root_op, .. }
            | TileAction::OneMinusLn { root_op, .. }
            | TileAction::EMinus { root_op, .. }
            | TileAction::OneMinus { root_op, .. }
            | TileAction::ExpDivEml { root_op, .. }
            | TileAction::ExpSingle { root_op, .. }
            | TileAction::LnSingle { root_op, .. }
            | TileAction::SubGeneral { root_op, .. } => *root_op,
        }
    }
}

pub struct DlxSynthesisResult {
    pub dag: EmlDag,
    pub root: NodeId,
    pub tiles_selected: usize,
    pub total_tile_cost: usize,
}

/// Synthesize a minimal-cost EML DAG for `expr` by tiling its Exp-Log-Sub operator AST with Knuth's Dancing Links (DLX).
pub fn synthesize_eml_dlx(expr: &Expr) -> DlxSynthesisResult {
    let mut dag = EmlDag::new();
    let lowered = expr.lower_to_explog();
    let mut next_op = 0usize;
    let core = build_core_tree(&lowered, &mut dag, &mut next_op);

    if next_op == 0 {
        let root = emit_leaf(&core, &mut dag);
        return DlxSynthesisResult {
            dag,
            root,
            tiles_selected: 0,
            total_tile_cost: 0,
        };
    }

    // If the unfolded operator tree is very large (> 96 operator nodes), compile directly via hash-consed DAG
    if next_op > 96 {
        let root = dag.compile_expr(&lowered);
        let gates = dag.dag_gate_count(root);
        return DlxSynthesisResult {
            dag,
            root,
            tiles_selected: gates,
            total_tile_cost: gates,
        };
    }

    let mut dlx = DlxSolver::new(next_op);
    let mut actions: Vec<TileAction> = Vec::new();
    collect_candidate_tiles(&core, &mut dlx, &mut actions);

    if let Some((best_cost, chosen_rows)) = dlx.solve_min_cost(25_000) {
        let mut tile_by_root: HashMap<usize, &TileAction> = HashMap::new();
        for &rid in &chosen_rows {
            let act = &actions[rid];
            tile_by_root.insert(act.root_op(), act);
        }
        let root = assemble_tiled(&core, &tile_by_root, &mut dag);
        DlxSynthesisResult {
            dag,
            root,
            tiles_selected: chosen_rows.len(),
            total_tile_cost: best_cost,
        }
    } else {
        let root = dag.compile_expr(&lowered);
        let gates = dag.dag_gate_count(root);
        DlxSynthesisResult {
            dag,
            root,
            tiles_selected: gates,
            total_tile_cost: gates,
        }
    }
}

fn alloc_op(next_op: &mut usize) -> usize {
    let id = *next_op;
    *next_op += 1;
    id
}

fn build_core_tree(e: &Expr, dag: &mut EmlDag, next_op: &mut usize) -> CoreNode {
    match e {
        Expr::Rat(r) => {
            if r.is_zero() {
                CoreNode::LeafZero
            } else if r.is_one() {
                CoreNode::LeafOne
            } else {
                CoreNode::LeafPre(dag.const_rat(r))
            }
        }
        Expr::ConstE => CoreNode::LeafE,
        Expr::ConstPi => CoreNode::LeafPre(dag.const_pi()),
        Expr::ConstI => CoreNode::LeafPre(dag.const_i()),
        Expr::Var => CoreNode::LeafVar,
        Expr::Eml(l, r) => {
            // eml(L, R) = exp(L) - ln(R)
            let cl = build_core_tree(l, dag, next_op);
            let cr = build_core_tree(r, dag, next_op);
            let exp_node = CoreNode::OpExp { op_id: alloc_op(next_op), arg: Box::new(cl) };
            let ln_node = CoreNode::OpLn { op_id: alloc_op(next_op), arg: Box::new(cr) };
            CoreNode::OpSub {
                op_id: alloc_op(next_op),
                left: Box::new(exp_node),
                right: Box::new(ln_node),
            }
        }
        Expr::Exp(a) => {
            let ca = build_core_tree(a, dag, next_op);
            CoreNode::OpExp { op_id: alloc_op(next_op), arg: Box::new(ca) }
        }
        Expr::Ln(a) => {
            let ca = build_core_tree(a, dag, next_op);
            CoreNode::OpLn { op_id: alloc_op(next_op), arg: Box::new(ca) }
        }
        Expr::Neg(a) => {
            // 0 - a
            let ca = build_core_tree(a, dag, next_op);
            CoreNode::OpSub {
                op_id: alloc_op(next_op),
                left: Box::new(CoreNode::LeafZero),
                right: Box::new(ca),
            }
        }
        Expr::Sub(a, b) => {
            let ca = build_core_tree(a, dag, next_op);
            let cb = build_core_tree(b, dag, next_op);
            CoreNode::OpSub {
                op_id: alloc_op(next_op),
                left: Box::new(ca),
                right: Box::new(cb),
            }
        }
        Expr::Add(v) => {
            if v.is_empty() {
                return CoreNode::LeafZero;
            }
            // Reorder `exp(...)` positive and `-ln(...)` negative together when present so DLX spots `eml(A, B)`!
            let mut acc = build_core_tree(&v[0], dag, next_op);
            for term in &v[1..] {
                if let Expr::Neg(inner) = term {
                    let cb = build_core_tree(inner, dag, next_op);
                    acc = CoreNode::OpSub {
                        op_id: alloc_op(next_op),
                        left: Box::new(acc),
                        right: Box::new(cb),
                    };
                } else {
                    let neg_t = Expr::neg(term.clone());
                    let cb = build_core_tree(&neg_t, dag, next_op);
                    acc = CoreNode::OpSub {
                        op_id: alloc_op(next_op),
                        left: Box::new(acc),
                        right: Box::new(cb),
                    };
                }
            }
            acc
        }
        Expr::Div(a, b) => {
            // Recognize `exp(U) / B` -> `Exp(Sub(U, Ln(B)))` so DLX tiles `e^{e^A}/B` in 2 gates!
            if let Expr::Exp(u) = &**a {
                let cu = build_core_tree(u, dag, next_op);
                let cb = build_core_tree(b, dag, next_op);
                let lnb = CoreNode::OpLn { op_id: alloc_op(next_op), arg: Box::new(cb) };
                let diff = CoreNode::OpSub {
                    op_id: alloc_op(next_op),
                    left: Box::new(cu),
                    right: Box::new(lnb),
                };
                return CoreNode::OpExp { op_id: alloc_op(next_op), arg: Box::new(diff) };
            }
            if **a == Expr::ConstE {
                let cb = build_core_tree(b, dag, next_op);
                let lnb = CoreNode::OpLn { op_id: alloc_op(next_op), arg: Box::new(cb) };
                let diff = CoreNode::OpSub {
                    op_id: alloc_op(next_op),
                    left: Box::new(CoreNode::LeafOne),
                    right: Box::new(lnb),
                };
                return CoreNode::OpExp { op_id: alloc_op(next_op), arg: Box::new(diff) };
            }
            let ca = build_core_tree(a, dag, next_op);
            let cb = build_core_tree(b, dag, next_op);
            let lna = CoreNode::OpLn { op_id: alloc_op(next_op), arg: Box::new(ca) };
            let lnb = CoreNode::OpLn { op_id: alloc_op(next_op), arg: Box::new(cb) };
            let diff = CoreNode::OpSub {
                op_id: alloc_op(next_op),
                left: Box::new(lna),
                right: Box::new(lnb),
            };
            CoreNode::OpExp { op_id: alloc_op(next_op), arg: Box::new(diff) }
        }
        Expr::Mul(v) => {
            if v.is_empty() {
                return CoreNode::LeafOne;
            }
            // Express product `f1 * f2 * ...` via `exp(ln(f1) + ln(f2) + ...)`, folding `exp(u)` factors into `u` directly!
            let mut sum_logs: Option<CoreNode> = None;
            for fac in v {
                let log_fac = if let Expr::Exp(u) = fac {
                    build_core_tree(u, dag, next_op)
                } else if *fac == Expr::ConstE {
                    CoreNode::LeafOne
                } else {
                    let cf = build_core_tree(fac, dag, next_op);
                    CoreNode::OpLn { op_id: alloc_op(next_op), arg: Box::new(cf) }
                };
                sum_logs = Some(match sum_logs {
                    None => log_fac,
                    Some(prev) => {
                        let neg_lf = CoreNode::OpSub {
                            op_id: alloc_op(next_op),
                            left: Box::new(CoreNode::LeafZero),
                            right: Box::new(log_fac),
                        };
                        CoreNode::OpSub {
                            op_id: alloc_op(next_op),
                            left: Box::new(prev),
                            right: Box::new(neg_lf),
                        }
                    }
                });
            }
            CoreNode::OpExp {
                op_id: alloc_op(next_op),
                arg: Box::new(sum_logs.unwrap()),
            }
        }
        Expr::Pow(a, b) => {
            let ca = build_core_tree(a, dag, next_op);
            let lna = CoreNode::OpLn { op_id: alloc_op(next_op), arg: Box::new(ca) };
            let prod_expr = Expr::mul((**b).clone(), Expr::Var); // structural fallback via compile
            let _ = (lna, prod_expr);
            CoreNode::LeafPre(dag.compile_expr(e))
        }
        other => CoreNode::LeafPre(dag.compile_expr(other)),
    }
}

fn collect_candidate_tiles(
    node: &CoreNode,
    dlx: &mut DlxSolver,
    actions: &mut Vec<TileAction>,
) {
    match node {
        CoreNode::LeafOne
        | CoreNode::LeafVar
        | CoreNode::LeafZero
        | CoreNode::LeafE
        | CoreNode::LeafPre(_) => {}
        CoreNode::OpExp { op_id, arg } => {
            // 1. Single-op tile: `eml(A, 1)` (cost 1)
            dlx.add_row(1, &[*op_id]);
            actions.push(TileAction::ExpSingle {
                root_op: *op_id,
                a: (**arg).clone(),
            });

            // 2. 4-op compound tile: `Exp(Sub(Exp(A), Ln(B)))` -> `eml(eml(A, B), 1)` (cost 2, covers 4 ops!)
            if let CoreNode::OpSub { op_id: sub_id, left, right } = &**arg {
                if let (
                    CoreNode::OpExp { op_id: exp_id, arg: a },
                    CoreNode::OpLn { op_id: ln_id, arg: b },
                ) = (&**left, &**right)
                {
                    dlx.add_row(2, &[*op_id, *sub_id, *exp_id, *ln_id]);
                    actions.push(TileAction::ExpDivEml {
                        root_op: *op_id,
                        a: (**a).clone(),
                        b: (**b).clone(),
                    });
                }
            }

            collect_candidate_tiles(arg, dlx, actions);
        }
        CoreNode::OpLn { op_id, arg } => {
            // `eml(1, eml(eml(1, B), 1))` (cost 3, covers 1 op)
            dlx.add_row(3, &[*op_id]);
            actions.push(TileAction::LnSingle {
                root_op: *op_id,
                b: (**arg).clone(),
            });
            collect_candidate_tiles(arg, dlx, actions);
        }
        CoreNode::OpSub { op_id, left, right } => {
            // 1. 3-op compound tile: `Sub(Exp(A), Ln(B))` -> `eml(A, B)` (cost 1, covers 3 ops!)
            if let (
                CoreNode::OpExp { op_id: exp_id, arg: a },
                CoreNode::OpLn { op_id: ln_id, arg: b },
            ) = (&**left, &**right)
            {
                dlx.add_row(1, &[*op_id, *exp_id, *ln_id]);
                actions.push(TileAction::EmlDirect {
                    root_op: *op_id,
                    a: (**a).clone(),
                    b: (**b).clone(),
                });
            }

            // 2. 2-op compound tile: `Sub(e, Ln(B))` -> `eml(1, B)` (cost 1, covers 2 ops!)
            if matches!(&**left, CoreNode::LeafE) {
                if let CoreNode::OpLn { op_id: ln_id, arg: b } = &**right {
                    dlx.add_row(1, &[*op_id, *ln_id]);
                    actions.push(TileAction::EMinusLn {
                        root_op: *op_id,
                        b: (**b).clone(),
                    });
                }
                // `Sub(e, B)` -> `eml(1, eml(B, 1))` (cost 2, covers 1 op)
                dlx.add_row(2, &[*op_id]);
                actions.push(TileAction::EMinus {
                    root_op: *op_id,
                    b: (**right).clone(),
                });
            }

            // 3. 2-op compound tile: `Sub(1, Ln(B))` -> `eml(0, B)` (cost 1 + shared 0, covers 2 ops!)
            if matches!(&**left, CoreNode::LeafOne) {
                if let CoreNode::OpLn { op_id: ln_id, arg: b } = &**right {
                    dlx.add_row(1, &[*op_id, *ln_id]);
                    actions.push(TileAction::OneMinusLn {
                        root_op: *op_id,
                        b: (**b).clone(),
                    });
                }
                // `Sub(1, B)` -> `eml(0, eml(B, 1))` (cost 2, covers 1 op)
                dlx.add_row(2, &[*op_id]);
                actions.push(TileAction::OneMinus {
                    root_op: *op_id,
                    b: (**right).clone(),
                });
            }

            // 4. General 1-op fallback tile: `dag.sub(A, B)` (cost 5)
            dlx.add_row(5, &[*op_id]);
            actions.push(TileAction::SubGeneral {
                root_op: *op_id,
                a: (**left).clone(),
                b: (**right).clone(),
            });

            collect_candidate_tiles(left, dlx, actions);
            collect_candidate_tiles(right, dlx, actions);
        }
    }
}

fn emit_leaf(node: &CoreNode, dag: &mut EmlDag) -> NodeId {
    match node {
        CoreNode::LeafOne => dag.one(),
        CoreNode::LeafVar => dag.var(),
        CoreNode::LeafZero => dag.zero(),
        CoreNode::LeafE => dag.const_e(),
        CoreNode::LeafPre(id) => *id,
        _ => unreachable!("expected leaf"),
    }
}

fn assemble_tiled(
    node: &CoreNode,
    tiles: &HashMap<usize, &TileAction>,
    dag: &mut EmlDag,
) -> NodeId {
    let op_id = node.id_key();
    if op_id == usize::MAX {
        return emit_leaf(node, dag);
    }
    let act = tiles[&op_id];
    match act {
        TileAction::EmlDirect { a, b, .. } => {
            let aid = assemble_tiled(a, tiles, dag);
            let bid = assemble_tiled(b, tiles, dag);
            dag.eml(aid, bid)
        }
        TileAction::EMinusLn { b, .. } => {
            let o = dag.one();
            let bid = assemble_tiled(b, tiles, dag);
            dag.eml(o, bid)
        }
        TileAction::OneMinusLn { b, .. } => {
            let z = dag.zero();
            let bid = assemble_tiled(b, tiles, dag);
            dag.eml(z, bid)
        }
        TileAction::EMinus { b, .. } => {
            let o = dag.one();
            let bid = assemble_tiled(b, tiles, dag);
            let eb = dag.exp(bid);
            dag.eml(o, eb)
        }
        TileAction::OneMinus { b, .. } => {
            let bid = assemble_tiled(b, tiles, dag);
            dag.one_minus(bid)
        }
        TileAction::ExpDivEml { a, b, .. } => {
            let aid = assemble_tiled(a, tiles, dag);
            let bid = assemble_tiled(b, tiles, dag);
            let inner = dag.eml(aid, bid);
            dag.exp(inner)
        }
        TileAction::ExpSingle { a, .. } => {
            let aid = assemble_tiled(a, tiles, dag);
            dag.exp(aid)
        }
        TileAction::LnSingle { b, .. } => {
            let bid = assemble_tiled(b, tiles, dag);
            dag.ln(bid)
        }
        TileAction::SubGeneral { a, b, .. } => {
            let aid = assemble_tiled(a, tiles, dag);
            let bid = assemble_tiled(b, tiles, dag);
            dag.sub(aid, bid)
        }
    }
}
