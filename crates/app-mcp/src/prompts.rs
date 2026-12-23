//! Prompts: starting points a person can pick in their MCP client.

use rmcp::model::{GetPromptResult, JsonObject, Prompt, PromptArgument, PromptMessage, Role};

struct Spec {
    name: &'static str,
    title: &'static str,
    description: &'static str,
    arguments: &'static [(&'static str, &'static str, bool)],
    template: &'static str,
}

const PROMPTS: &[Spec] = &[
    Spec {
        name: "explore-table",
        title: "Explore a table",
        description: "Describe a table's columns and suggest analyses that fit them.",
        arguments: &[("table", "Table id or name (the current table when left out)", false)],
        template: "Use the AnovaCraft tools to explore {table}. Call describe_table, then summarize_columns for \
the numeric columns. Point out missing values, outliers and skewed columns, then suggest two or three analyses \
from list_analyses that fit the columns, saying which column plays which role. Run none of them yet.",
    },
    Spec {
        name: "fit-model",
        title: "Fit and check a model",
        description: "Fit a linear model and check its assumptions.",
        arguments: &[
            ("response", "The column to model", true),
            ("predictors", "The columns that explain it, separated by commas", true),
            ("table", "Table id or name (the current table when left out)", false),
        ],
        template: "With the AnovaCraft tools, fit a linear model of {response} on {predictors} in {table}: \
call describe_analysis for linear-model, then run_analysis. Read the report with get_report and explain the \
fit, the effect tests and the parameter estimates in plain language. Then check the residual plots and say \
whether the model's assumptions look reasonable, and what to try if they do not.",
    },
    Spec {
        name: "design-experiment",
        title: "Design an experiment",
        description: "Choose and build a designed experiment for the given factors and goal.",
        arguments: &[
            ("factors", "The factors with their low and high settings", true),
            ("goal", "What the experiment should find out (screening, optimizing, ...)", true),
        ],
        template: "I want to run an experiment. Factors: {factors}. Goal: {goal}. Recommend a design \
(type, number of runs, center points, replicates) and explain why, then build it with create_design and show \
me the run sheet with read_rows.",
    },
    Spec {
        name: "check-capability",
        title: "Check process capability",
        description: "Control chart and capability of a measured column against its limits.",
        arguments: &[
            ("column", "The measured column", true),
            ("limits", "Lower and upper specification limits, or a target", true),
            ("table", "Table id or name (the current table when left out)", false),
        ],
        template: "Use the AnovaCraft tools on {table}: run a control chart of {column} (control-chart), \
then a capability analysis (process-capability) with specification limits {limits}. Use describe_analysis for the \
settings. Tell me whether the process is stable, what its capability indices are, and what share of parts \
is expected out of specification.",
    },
];

/// Every prompt.
pub(crate) fn list() -> Vec<Prompt> {
    PROMPTS
        .iter()
        .map(|p| {
            let args = p
                .arguments
                .iter()
                .map(|&(name, description, required)| {
                    PromptArgument::new(name).with_description(description).with_required(required)
                })
                .collect();
            let mut prompt = Prompt::new(p.name, Some(p.description), Some(args));
            prompt.title = Some(p.title.to_owned());
            prompt
        })
        .collect()
}

/// Prompt `name` filled in with `args` (missing optional arguments read as
/// "the current table").
pub(crate) fn get(name: &str, args: &JsonObject) -> Option<GetPromptResult> {
    let spec = PROMPTS.iter().find(|p| p.name == name)?;
    let mut text = spec.template.to_owned();
    for &(arg, _, _) in spec.arguments {
        let value = args
            .get(arg)
            .and_then(|v| v.as_str().map(str::to_owned).or_else(|| (!v.is_null()).then(|| v.to_string())))
            .filter(|v| !v.trim().is_empty());
        let value = match (value, arg) {
            (Some(v), "table") => format!("the table {v}"),
            (Some(v), _) => v,
            (None, "table") => "the current table".to_owned(),
            (None, _) => format!("(ask me for the {arg})"),
        };
        text = text.replace(&format!("{{{arg}}}"), &value);
    }
    Some(GetPromptResult::new(vec![PromptMessage::new_text(Role::User, text)]).with_description(spec.description))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_placeholder_is_an_argument() {
        for p in PROMPTS {
            let filled = get(p.name, &JsonObject::new()).unwrap();
            let text = serde_json::to_string(&filled).unwrap();
            assert!(!text.contains('{') || !text.contains("}\""), "{}", p.name);
            for &(arg, _, _) in p.arguments {
                assert!(p.template.contains(&format!("{{{arg}}}")), "{} lacks {arg}", p.name);
            }
        }
        let mut args = JsonObject::new();
        args.insert("response".into(), "Yield".into());
        args.insert("predictors".into(), "Temp, Time".into());
        let filled = serde_json::to_string(&get("fit-model", &args).unwrap()).unwrap();
        assert!(filled.contains("Yield on Temp, Time in the current table"), "{filled}");
        assert!(get("nothing", &args).is_none());
    }

    /// Analysis kinds named in parentheses in a prompt, such as
    /// "(control-chart)", exist.
    #[test]
    fn prompts_name_existing_analyses() {
        let kinds: Vec<&str> = app_agent::analyses().iter().map(|a| a.kind).collect();
        for p in PROMPTS {
            for part in p.template.split('(').skip(1) {
                let Some(name) = part.split(')').next() else { continue };
                if name.contains('-') && !name.contains(' ') {
                    assert!(kinds.contains(&name), "prompt {} names {name}, which is not an analysis", p.name);
                }
            }
        }
    }
}
