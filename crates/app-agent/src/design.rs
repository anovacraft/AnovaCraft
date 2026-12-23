//! `create_design`: designed experiments, built by the code behind the
//! Design menu's dialogs.

use app_model::doe::{
    DesignKind, DesignRequest, MixtureDesignRequest, MixtureKind, create_mixture_design, design_project,
};
use serde_json::{Value, json};
use stat_data::RowStateManager;
use stat_doe::{AxialDistance, Factor, Units};
use stat_script::DocumentChange;

use crate::read::{count, required, text};
use crate::{AgentError, AgentResult, Context, Outcome};

fn invalid(m: impl Into<String>) -> AgentError {
    AgentError::InvalidArguments(m.into())
}

/// The factor list: `[{name, low, high, levels}]`.
fn factors(args: &Value) -> AgentResult<Vec<(Factor, Option<usize>)>> {
    let list = args.get("factors").and_then(Value::as_array).filter(|l| !l.is_empty()).ok_or_else(|| {
        invalid("`factors` must be a list such as [{\"name\": \"Temp\", \"low\": 150, \"high\": 200}]")
    })?;
    list.iter()
        .map(|f| {
            let name = f
                .get("name")
                .and_then(Value::as_str)
                .filter(|n| !n.trim().is_empty())
                .ok_or_else(|| invalid("every factor needs a `name`"))?;
            let low = f.get("low").and_then(Value::as_f64).unwrap_or(-1.0);
            let high = f.get("high").and_then(Value::as_f64).unwrap_or(1.0);
            let levels = f.get("levels").and_then(Value::as_u64).and_then(|l| usize::try_from(l).ok());
            Ok((Factor::new(name.trim(), low, high), levels))
        })
        .collect()
}

fn seed(args: &Value, key: &str, default: u64) -> AgentResult<Option<u64>> {
    match args.get(key) {
        None | Some(Value::Null) | Some(Value::Bool(true)) => Ok(Some(default)),
        Some(Value::Bool(false)) => Ok(None),
        Some(v) => v.as_u64().map(Some).ok_or_else(|| invalid(format!("`{key}`: a whole-number seed, or false"))),
    }
}

fn axial(args: &Value) -> AgentResult<(AxialDistance, bool)> {
    match args.get("axial") {
        None | Some(Value::Null) => Ok((AxialDistance::Rotatable, false)),
        Some(Value::Number(x)) => {
            let a = x.as_f64().filter(|a| *a > 0.0).ok_or_else(|| invalid("`axial`: a positive number"))?;
            Ok((AxialDistance::Custom(a), false))
        }
        Some(Value::String(s)) => match s.as_str() {
            "rotatable" => Ok((AxialDistance::Rotatable, false)),
            "face-centered" | "face-centred" | "face centered" => Ok((AxialDistance::FaceCentered, false)),
            "spherical" => Ok((AxialDistance::Spherical, false)),
            "inscribed" => Ok((AxialDistance::Rotatable, true)),
            other => Err(invalid(format!(
                "`axial`: {other:?}; use \"rotatable\", \"face-centered\", \"spherical\", \"inscribed\" or a number"
            ))),
        },
        Some(_) => Err(invalid("`axial`: a name or a number")),
    }
}

fn mixture(design: &str, args: &Value) -> AgentResult<MixtureDesignRequest> {
    let comps = factors(args)?;
    let kind = match design {
        "simplex-lattice" => MixtureKind::Lattice { degree: count(args, "degree")?.unwrap_or(2), centroid: false },
        "simplex-centroid" => MixtureKind::Centroid,
        _ => MixtureKind::ExtremeVertices { centroids: 1, overall: true },
    };
    let total = args.get("total").and_then(Value::as_f64).unwrap_or(1.0);
    let mut request = MixtureDesignRequest::new(kind, comps.len());
    request.components = comps.iter().map(|(f, _)| f.name.clone()).collect();
    request.total = total;
    request.replicates = count(args, "replicates")?.unwrap_or(1).max(1);
    request.randomize = seed(args, "randomize", 1)?;
    request.response = text(args, "response").unwrap_or("Y").to_owned();
    if matches!(kind, MixtureKind::ExtremeVertices { .. }) {
        // Bounds given per component; a missing lower bound is 0 and a
        // missing upper bound the total.
        let list = args.get("factors").and_then(Value::as_array).cloned().unwrap_or_default();
        let bound = |i: usize, key: &str, default: f64| {
            list.get(i).and_then(|f| f.get(key)).and_then(Value::as_f64).unwrap_or(default)
        };
        request.lower = (0..comps.len()).map(|i| bound(i, "low", 0.0)).collect();
        request.upper = (0..comps.len()).map(|i| bound(i, "high", total)).collect();
    }
    Ok(request)
}

pub(crate) fn create_design(args: &Value, _context: &Context<'_>) -> AgentResult<Outcome> {
    let design = required(args, "design")?.trim().to_lowercase().replace([' ', '_'], "-");
    let response = text(args, "response").unwrap_or("Y").to_owned();
    if matches!(design.as_str(), "simplex-lattice" | "simplex-centroid" | "extreme-vertices") {
        let request = mixture(&design, args)?;
        let (table, built) = create_mixture_design(&request).map_err(|e| AgentError::Failed(e.to_string()))?;
        let n = table.n_rows();
        let name = table.name().to_owned();
        let project = app_model::Project {
            rows: RowStateManager::new(n),
            table,
            reports: Vec::new(),
            origin: None,
            external: None,
            scripts: Vec::new(),
        };
        let columns: Vec<String> = project.table.columns().iter().map(|c| c.name.clone()).collect();
        let text = format!(
            "Created the mixture design {name:?} with {n} blends of {}; enter results in {response:?}, then analyse with run_analysis(\"mixture-model\").",
            built.components.join(", ")
        );
        return Ok(Outcome {
            text,
            data: json!({ "name": name, "runs": n, "columns": columns }),
            images: Vec::new(),
            changes: vec![DocumentChange::New { project: Box::new(project) }],
            script: format!("// Design ▸ mixture design ({design}) with components {}", built.components.join(", ")),
        });
    }
    let list = factors(args)?;
    let k = list.len();
    let model = text(args, "model").unwrap_or("interactions").to_owned();
    let runs = count(args, "runs")?;
    let search_seed = seed(args, "seed", 1)?.unwrap_or(1);
    let kind = match design.as_str() {
        "full-factorial" | "two-level-factorial" | "factorial" => DesignKind::TwoLevelFactorial,
        "three-level-factorial" => DesignKind::ThreeLevelFactorial,
        "general-factorial" | "mixed-level-factorial" => {
            DesignKind::GeneralFactorial { levels: list.iter().map(|(_, l)| l.unwrap_or(2)).collect() }
        }
        "fractional-factorial" => DesignKind::FractionalFactorial {
            p: count(args, "fraction")?
                .ok_or_else(|| invalid("a fractional factorial needs `fraction` (p in 2^(k−p))"))?,
        },
        "plackett-burman" => DesignKind::PlackettBurman,
        "definitive-screening" => {
            DesignKind::DefinitiveScreening { extra_runs: count(args, "extra_runs")?.unwrap_or(0) }
        }
        "central-composite" => {
            let (alpha, inscribed) = axial(args)?;
            DesignKind::CentralComposite { alpha, inscribed }
        }
        "box-behnken" => DesignKind::BoxBehnken,
        "d-optimal" | "i-optimal" => {
            let runs = runs.ok_or_else(|| invalid("an optimal design needs `runs`"))?;
            let constraints = text(args, "constraints").unwrap_or_default().to_owned();
            if design == "d-optimal" {
                DesignKind::DOptimal { formula: model.clone(), runs, starts: 20, seed: search_seed, constraints }
            } else {
                DesignKind::IOptimal { formula: model.clone(), runs, starts: 20, seed: search_seed, constraints }
            }
        }
        other => {
            return Err(invalid(format!(
                "unknown design {other:?}; use full-factorial, three-level-factorial, general-factorial, fractional-factorial, plackett-burman, definitive-screening, central-composite, box-behnken, d-optimal, i-optimal, simplex-lattice, simplex-centroid or extreme-vertices"
            )));
        }
    };
    let mut request = DesignRequest::new(kind, k);
    request.factors = list.into_iter().map(|(f, _)| f).collect();
    request.center_points = count(args, "center_points")?;
    if matches!(request.kind, DesignKind::DefinitiveScreening { .. }) && request.center_points.is_none() {
        request.center_points = Some(1);
    }
    request.randomize = seed(args, "randomize", 1)?;
    request.units = if args.get("coded").and_then(Value::as_bool) == Some(true) { Units::Coded } else { Units::Actual };
    request.response = response.clone();
    let label = request.kind.label();
    let (project, description) = design_project(&request).map_err(|e| AgentError::Failed(e.to_string()))?;
    let n = project.table.n_rows();
    let name = project.table.name().to_owned();
    let columns: Vec<String> = project.table.columns().iter().map(|c| c.name.clone()).collect();
    let next = match request.kind {
        DesignKind::CentralComposite { .. } | DesignKind::BoxBehnken | DesignKind::ThreeLevelFactorial => {
            "response-surface"
        }
        DesignKind::DOptimal { .. } | DesignKind::IOptimal { .. } | DesignKind::GeneralFactorial { .. } => {
            "linear-model"
        }
        _ => "factorial-analysis",
    };
    let text = format!(
        "Created a {label} design {name:?} with {n} runs. {description}\n\nEnter the results in {response:?}, then analyse it with run_analysis(\"{next}\")."
    );
    Ok(Outcome {
        text,
        data: json!({ "name": name, "runs": n, "columns": columns, "description": description, "analyse_with": next }),
        images: Vec::new(),
        changes: vec![DocumentChange::New { project: Box::new(project) }],
        script: format!(
            "// Design ▸ {label} with factors {}",
            request.factors.iter().map(|f| f.name.as_str()).collect::<Vec<_>>().join(", ")
        ),
    })
}
