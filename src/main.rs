#[derive(Debug)]
struct ShiftLog {
    shift: &'static str,
    pressure_bar: f64,
    flow_m3_min: f64,
    power_kw: f64,
    production_units: f64,
}

fn specific_power(log: &ShiftLog) -> f64 {
    log.power_kw / log.flow_m3_min.max(0.1)
}

fn leak_risk(log: &ShiftLog) -> &'static str {
    let sp = specific_power(log);
    if sp > 8.2 && log.production_units < 900.0 {
        "HIGH"
    } else if sp > 7.4 {
        "MEDIUM"
    } else {
        "LOW"
    }
}

fn main() {
    let logs = vec![
        ShiftLog { shift: "Day", pressure_bar: 7.2, flow_m3_min: 42.0, power_kw: 285.0, production_units: 1120.0 },
        ShiftLog { shift: "Evening", pressure_bar: 7.5, flow_m3_min: 39.0, power_kw: 318.0, production_units: 860.0 },
        ShiftLog { shift: "Night", pressure_bar: 7.8, flow_m3_min: 34.0, power_kw: 305.0, production_units: 510.0 },
    ];

    let energy_rate = 0.12;
    println!("Automated Plant Utility & Compressor Cost Optimizer");

    for log in logs {
        let sp = specific_power(&log);
        let hourly_cost = log.power_kw * energy_rate;
        let recommended_pressure = if leak_risk(&log) == "HIGH" { log.pressure_bar - 0.4 } else { log.pressure_bar - 0.1 };

        println!(
            "{} shift | specific power {:.2} kW/(m3/min) | cost ${:.2}/hr | leak risk {} | target pressure {:.1} bar",
            log.shift,
            sp,
            hourly_cost,
            leak_risk(&log),
            recommended_pressure
        );
    }
}
