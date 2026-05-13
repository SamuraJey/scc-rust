use super::RenderOptions;

pub(super) struct CocomoModel {
    pub(super) label: String,
    pub(super) a: f64,
    pub(super) b: f64,
    pub(super) c: f64,
    pub(super) d: f64,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct CocomoEstimate {
    pub(super) effort: f64,
    pub(super) cost: f64,
    pub(super) schedule: f64,
    pub(super) people: f64,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct LocomoPreset {
    pub(super) name: &'static str,
    pub(super) input_price: f64,
    pub(super) output_price: f64,
    pub(super) tps: f64,
}

#[derive(Debug, Clone)]
pub(super) struct LocomoEstimate {
    pub(super) input_tokens: f64,
    pub(super) output_tokens: f64,
    pub(super) cost: f64,
    pub(super) generation_seconds: f64,
    pub(super) review_hours: f64,
    pub(super) average_complexity_multiplier: f64,
    pub(super) iteration_factor: f64,
    pub(super) preset: String,
}

pub(super) fn cocomo_model(project_type: &str) -> CocomoModel {
    match project_type.to_ascii_lowercase().as_str() {
        "organic" => CocomoModel {
            label: "organic".to_string(),
            a: 2.4,
            b: 1.05,
            c: 2.5,
            d: 0.38,
        },
        "semi-detached" => CocomoModel {
            label: "semi-detached".to_string(),
            a: 3.0,
            b: 1.12,
            c: 2.5,
            d: 0.35,
        },
        "embedded" => CocomoModel {
            label: "embedded".to_string(),
            a: 3.6,
            b: 1.20,
            c: 2.5,
            d: 0.32,
        },
        _ => custom_cocomo_model(project_type).unwrap_or_else(|| cocomo_model("organic")),
    }
}

fn custom_cocomo_model(project_type: &str) -> Option<CocomoModel> {
    let parts = project_type.split(',').collect::<Vec<_>>();
    if parts.len() != 5 {
        return None;
    }
    let a = parts[1].parse().ok()?;
    let b = parts[2].parse().ok()?;
    let c = parts[3].parse().ok()?;
    let d = parts[4].parse().ok()?;
    Some(CocomoModel {
        label: project_type.to_string(),
        a,
        b,
        c,
        d,
    })
}

pub(super) fn cocomo_estimates(code: usize, options: &RenderOptions) -> CocomoEstimate {
    let model = cocomo_model(&options.cocomo_project_type);
    cocomo_estimates_with_model(code, options, &model)
}

pub(super) fn cocomo_estimates_with_model(
    code: usize,
    options: &RenderOptions,
    model: &CocomoModel,
) -> CocomoEstimate {
    let effort = model.a * (code as f64 / 1_000.0).powf(model.b) * options.eaf;
    let schedule = model.c * (model.d * effort.ln()).exp();
    let people = if schedule > 0.0 {
        effort / schedule
    } else {
        0.0
    };
    let monthly_wage = (options.avg_wage / 12) as f64;
    let cost = effort * monthly_wage * options.overhead;
    CocomoEstimate {
        effort,
        cost,
        schedule,
        people,
    }
}

fn locomo_preset(name: &str) -> LocomoPreset {
    match name.to_ascii_lowercase().as_str() {
        "large" => LocomoPreset {
            name: "large",
            input_price: 10.0,
            output_price: 30.0,
            tps: 30.0,
        },
        "small" => LocomoPreset {
            name: "small",
            input_price: 0.5,
            output_price: 2.0,
            tps: 100.0,
        },
        "local" => LocomoPreset {
            name: "local",
            input_price: 0.0,
            output_price: 0.0,
            tps: 15.0,
        },
        _ => LocomoPreset {
            name: "medium",
            input_price: 3.0,
            output_price: 15.0,
            tps: 50.0,
        },
    }
}

pub(super) fn locomo_estimate(
    code: usize,
    complexity: usize,
    options: &RenderOptions,
) -> LocomoEstimate {
    let preset = locomo_preset(&options.locomo_preset);
    let input_price = options.locomo_input_price.unwrap_or(preset.input_price);
    let output_price = options.locomo_output_price.unwrap_or(preset.output_price);
    let tps = options
        .locomo_tps
        .filter(|value| *value > 0.0)
        .unwrap_or(preset.tps);
    let mut tokens_per_line = 10.0;
    let mut base_input_per_line = 20.0;
    let mut complexity_weight = 5.0;
    let mut base_iterations = 1.5;
    let mut iteration_weight = 2.0;
    parse_locomo_config(
        &options.locomo_config,
        &mut tokens_per_line,
        &mut base_input_per_line,
        &mut complexity_weight,
        &mut base_iterations,
        &mut iteration_weight,
    );

    let density = if code == 0 {
        0.0
    } else {
        complexity as f64 / code as f64
    };
    let sqrt_density = density.sqrt();
    let complexity_factor = 1.0 + sqrt_density * complexity_weight;
    let mut iteration_factor = base_iterations + sqrt_density * iteration_weight;
    if let Some(cycles) = options.locomo_cycles.filter(|value| *value > 0.0) {
        iteration_factor = cycles;
    }
    let output_tokens = code as f64 * tokens_per_line * iteration_factor;
    let input_tokens = code as f64 * base_input_per_line * complexity_factor * iteration_factor;
    let cost =
        (input_tokens / 1_000_000.0) * input_price + (output_tokens / 1_000_000.0) * output_price;
    let generation_seconds = if tps > 0.0 { output_tokens / tps } else { 0.0 };
    let review_hours = code as f64 * options.locomo_review / 60.0;

    LocomoEstimate {
        input_tokens,
        output_tokens,
        cost,
        generation_seconds,
        review_hours,
        average_complexity_multiplier: complexity_factor * iteration_factor,
        iteration_factor,
        preset: preset.name.to_string(),
    }
}

fn parse_locomo_config(
    config: &str,
    tokens_per_line: &mut f64,
    base_input_per_line: &mut f64,
    complexity_weight: &mut f64,
    iterations: &mut f64,
    iteration_weight: &mut f64,
) {
    if config.is_empty() {
        return;
    }
    let parts = config.split(',').collect::<Vec<_>>();
    if parts.len() != 5 {
        return;
    }
    let parsed = parts
        .iter()
        .map(|part| part.trim().parse::<f64>())
        .collect::<Result<Vec<_>, _>>();
    let Ok(values) = parsed else {
        return;
    };
    *tokens_per_line = values[0];
    *base_input_per_line = values[1];
    *complexity_weight = values[2];
    *iterations = values[3];
    *iteration_weight = values[4];
}
