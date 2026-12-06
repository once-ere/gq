use cvode_rs::prelude::*;
use std::any::Any;
use std::f64::consts::PI;
use std::process::ExitCode;

const START_RADIUS: f64 = 1e-8;
const END_RADIUS: f64 = 10.0;
const SURFACE_FRACTION: f64 = 1e-6;

#[derive(Clone, Copy)]
enum Problem {
    Flrw,
    Axial,
    Sphere {
        central: f64,
        profile: bool,
    },
    Radial {
        central: f64,
        frequency_parameter: f64,
        surface_fraction: f64,
        profile: bool,
    },
    FreezeOut {
        lambda: f64,
        prefactor: f64,
        end: f64,
    },
}

fn problem(data: &Option<Box<dyn Any>>) -> Problem {
    *data
        .as_ref()
        .and_then(|x| x.downcast_ref())
        .expect("CVODE problem data")
}

fn equilibrium(x: f64, prefactor: f64) -> f64 {
    prefactor * x.powf(1.5) * (-x).exp()
}

fn rhs(t: f64, state: &N_Vector, rate: &N_Vector, data: &mut Option<Box<dyn Any>>) -> i32 {
    let y = NV_DATA_S(state);
    let mut dy = NV_DATA_S(rate);
    match problem(data) {
        Problem::Flrw => {
            let a = y[0];
            if a <= 0.0 {
                return 1;
            }
            dy[0] = a * ((a.powi(-3) + a.powi(-6)) / 3.0).sqrt();
        }
        Problem::Axial => {
            let (angle, speed) = (y[0], y[1]);
            let potential = 1.09 * (1.0 - angle.cos());
            let hubble = ((0.9 * (-3.0 * t).exp() + speed * speed / 2.0 + potential) / 3.0).sqrt();
            dy[0] = speed / hubble;
            dy[1] = -3.0 * speed - 1.09 * angle.sin() / hubble;
        }
        Problem::Sphere { .. } | Problem::Radial { .. } => {
            let (rho, mass) = (y[0], y[1]);
            let metric = 1.0 - 2.0 * mass / t;
            if metric <= 0.0 {
                return 1;
            }
            let area = 4.0 * PI * t * t;
            let pressure = rho * rho;
            dy[0] = -(1.0 + 2.0 * rho) * (mass + area * t * pressure) / (2.0 * t * t * metric);
            dy[1] = area * (rho + pressure);
            if let Problem::Radial {
                frequency_parameter,
                ..
            } = problem(data)
            {
                // Chandrasekhar form: zeta' = flux/P; flux' = -(Q + omega^2 W) zeta.
                let e_lambda = 1.0 / metric.sqrt();
                let e_phi = 1.0 / (1.0 + 2.0 * rho);
                let enthalpy = rho + 2.0 * pressure;
                let p_prime = 2.0 * rho * dy[0];
                let common = e_lambda * e_phi.powi(3) / (t * t);
                let p_coefficient = 2.0 * pressure * common;
                let q_coefficient = common
                    * (p_prime * p_prime / enthalpy
                        - 4.0 * p_prime / t
                        - 8.0 * PI * pressure * enthalpy / metric);
                let w_coefficient = enthalpy * e_lambda.powi(3) * e_phi / (t * t);
                dy[2] = y[3] / p_coefficient;
                dy[3] = -(q_coefficient + frequency_parameter * w_coefficient) * y[2];
            } else {
                dy[2] = area * rho / metric.sqrt();
            }
        }
        Problem::FreezeOut {
            lambda, prefactor, ..
        } => {
            let eq = equilibrium(t, prefactor);
            dy[0] = -(lambda / (t * t)) * (y[0] - eq) * (y[0] + eq);
        }
    }
    i32::from(dy.iter().any(|v| !v.is_finite()))
}

fn surface(_r: f64, y: &N_Vector, out: &mut [f64], data: &mut Option<Box<dyn Any>>) -> i32 {
    let target = match problem(data) {
        Problem::Sphere { central, .. } => central * SURFACE_FRACTION,
        Problem::Radial {
            central,
            surface_fraction,
            ..
        } => central * surface_fraction,
        _ => return -1,
    };
    out[0] = NV_DATA_S(y)[0] - target;
    0
}

fn checked(call: &str, code: i32) -> Result<(), String> {
    if code == CV_SUCCESS {
        Ok(())
    } else {
        Err(format!("{call} failed (SUNDIALS status {code})"))
    }
}

fn solve(system: Problem, rtol: f64) -> Result<Vec<Vec<f64>>, String> {
    let (start, end, initial, atol, intervals) = match system {
        Problem::Flrw => (0.0, 20.0, vec![1.0], rtol * 0.01, 40),
        Problem::Axial => (0.03_f64.ln(), 0.0, vec![2.9, 0.0], rtol * 0.01, 100),
        Problem::Sphere { central, profile } => (
            START_RADIUS,
            END_RADIUS,
            vec![central, 0.0, 0.0],
            rtol * central * 0.01,
            if profile { 3200 } else { 1 },
        ),
        Problem::Radial {
            central, profile, ..
        } => {
            // The regular center has zeta ~ r^3 and finite pulsation flux.
            let center_flux = 6.0 * central * central / (1.0 + 2.0 * central).powi(3);
            (
                START_RADIUS,
                END_RADIUS,
                vec![central, 0.0, START_RADIUS.powi(3), center_flux],
                rtol * central * 0.01,
                if profile { 3200 } else { 1 },
            )
        }
        Problem::FreezeOut { prefactor, end, .. } => {
            (1.0, end, vec![equilibrium(1.0, prefactor)], rtol * 1e-10, 1)
        }
    };
    let sphere = matches!(system, Problem::Sphere { .. } | Problem::Radial { .. });
    let mut ctx = None;
    checked(
        "SUNContext_Create",
        SUNContext_Create(SUN_COMM_NULL, &mut ctx),
    )?;
    let ctx = ctx.ok_or("missing SUNDIALS context")?;
    let n = initial.len() as sunindextype;
    let y = N_VNew_Serial(n, &ctx).ok_or("N_VNew_Serial failed")?;
    NV_DATA_S(&y).copy_from_slice(&initial);
    let mem = CVodeCreate(CV_BDF, &ctx).ok_or("CVodeCreate failed")?;
    checked("CVodeInit", CVodeInit(&mem, rhs, start, &y))?;
    checked(
        "CVodeSetUserData",
        CVodeSetUserData(&mem, Some(Box::new(system))),
    )?;
    checked("CVodeSStolerances", CVodeSStolerances(&mem, rtol, atol))?;
    let matrix = SUNDenseMatrix(n, n, &ctx).ok_or("SUNDenseMatrix failed")?;
    let dense = SUNLinSol_Dense(&y, &matrix, &ctx).ok_or("SUNLinSol_Dense failed")?;
    checked(
        "CVodeSetLinearSolver",
        CVodeSetLinearSolver(&mem, &dense, Some(&matrix)),
    )?;
    checked("CVodeSetMaxNumSteps", CVodeSetMaxNumSteps(&mem, 100_000))?;
    if sphere {
        checked("CVodeRootInit", CVodeRootInit(&mem, 1, Some(surface)))?;
        checked("CVodeSetRootDirection", CVodeSetRootDirection(&mem, &[-1]))?;
    }

    let mut rows = Vec::new();
    let mut t = start;
    for i in 1..=intervals {
        let target = start + (end - start) * f64::from(i) / f64::from(intervals);
        let flag = CVode(&mem, target, &y, &mut t, CV_NORMAL);
        let hit_surface = sphere && flag == CV_ROOT_RETURN;
        if !hit_surface {
            checked("CVode", flag)?;
            if t != target {
                return Err(format!("CVODE reached {t} instead of {target}"));
            }
        }
        let values = NV_DATA_S(&y);
        if !t.is_finite() || values.iter().any(|v| !v.is_finite()) {
            return Err(format!("non-finite CVODE solution at {t}"));
        }
        rows.push(std::iter::once(t).chain(values.iter().copied()).collect());
        if hit_surface {
            return Ok(rows);
        }
    }
    if sphere {
        return Err(format!("stellar surface not reached before r = {end}"));
    }
    Ok(rows)
}

fn finite(text: &str) -> Result<f64, String> {
    let value: f64 = text
        .parse()
        .map_err(|_| format!("expected a number, got {text:?}"))?;
    if value.is_finite() {
        Ok(value)
    } else {
        Err(format!("expected a finite number, got {text:?}"))
    }
}

fn positive(text: &str) -> Result<f64, String> {
    let value = finite(text)?;
    if value > 0.0 {
        Ok(value)
    } else {
        Err(format!("expected a positive number, got {text:?}"))
    }
}

fn run() -> Result<(), String> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let args: Vec<_> = args.iter().map(String::as_str).collect();
    let (system, tolerance) = match args.as_slice() {
        ["flrw", tol] => (Problem::Flrw, positive(tol)?),
        ["axial", tol] => (Problem::Axial, positive(tol)?),
        ["sphere", central, tol] | ["sphere", central, tol, "profile"] => (
            Problem::Sphere {
                central: positive(central)?,
                profile: args.len() == 4,
            },
            positive(tol)?,
        ),
        ["radial", central, omega, limit, tol]
        | ["radial", central, omega, limit, tol, "profile"] => {
            let surface_fraction = positive(limit)?;
            if surface_fraction >= 1.0 {
                return Err("surface fraction must be below one".into());
            }
            (
                Problem::Radial {
                    central: positive(central)?,
                    frequency_parameter: finite(omega)?,
                    surface_fraction,
                    profile: args.len() == 6,
                },
                positive(tol)?,
            )
        }
        ["freeze-out", lambda, prefactor, end, tol] => {
            let end = positive(end)?;
            if end <= 1.0 {
                return Err("freeze-out endpoint must exceed the initial x = 1".into());
            }
            (
                Problem::FreezeOut {
                    lambda: positive(lambda)?,
                    prefactor: positive(prefactor)?,
                    end,
                },
                positive(tol)?,
            )
        }
        _ => {
            return Err(
                "usage: sundials_solver (flrw|axial) RTOL | sphere CENTRAL RTOL [profile] \
                         | radial CENTRAL OMEGA2 SURFACE_FRACTION RTOL [profile] \
                         | freeze-out LAMBDA EQUILIBRIUM_PREFACTOR X_END RTOL"
                    .into(),
            )
        }
    };
    for row in solve(system, tolerance)? {
        let line: Vec<_> = row.iter().map(|v| format!("{v:.16e}")).collect();
        println!("{}", line.join("\t"));
    }
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("sundials_solver: {err}");
            ExitCode::FAILURE
        }
    }
}
