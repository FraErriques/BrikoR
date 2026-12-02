use common::common_data::{Couple, Domain, Crash, PI};
use crate::real_matrix::RealMatrix;

pub fn fabs(x: f64) -> f64 {
    x.abs()
}

pub fn fact(x: usize) -> f64 {
    let mut res = 1.0;
    let mut i = x;
    while i > 1 {
        res *= i as f64;
        i -= 1;
    }
    res
}

pub fn is_odd(index: usize) -> bool {
    index % 2 != 0
}

pub fn general_rounder(par: f64) -> f64 {
    const EPSILON: f64 = 1e-16;
    let is_negative = par < 0.0;
    let ipart = par as i64;
    let fpart = par - ipart as f64;
    if fpart.abs() < EPSILON {
        ipart as f64
    } else if fpart.abs() > (1.0 - EPSILON) {
        if is_negative {
            (ipart as f64) - 1.0
        } else {
            (ipart as f64) + 1.0
        }
    } else {
        par
    }
}

pub fn nat_pow(x: f64, n: usize) -> f64 {
    x.powi(n as i32)
}

pub fn pow_f64(base: f64, esp: f64) -> Result<f64, Domain> {
    if base.abs() > 1e-50 {
        Ok(base.powf(esp))
    } else {
        Err(1)
    }
}

pub fn ln(x: f64) -> Result<f64, Domain> {
    if x < 1e-60 {
        Err(1)
    } else {
        Ok(x.ln())
    }
}

pub fn exp(x: f64) -> f64 {
    x.exp()
}

pub fn traslatore_dominio_seni(x: f64) -> f64 {
    let two_pi = 2.0 * std::f64::consts::PI;
    x.rem_euclid(two_pi)
}

pub fn sin_f64(x: f64) -> f64 {
    x.sin()
}

pub fn cos_f64(x: f64) -> f64 {
    x.cos()
}

pub fn tan_f64(x: f64) -> Result<f64, Domain> {
    let denominator = x.cos();
    if denominator.abs() < 1e-60 {
        return Err(1);
    }
    Ok(x.tan())
}

pub fn arctan(y: f64) -> f64 {
    y.atan()
}

pub fn sinh(x: f64) -> f64 {
    x.sinh()
}

pub fn cosh(x: f64) -> f64 {
    x.cosh()
}

pub fn tanh(x: f64) -> f64 {
    x.tanh()
}

pub mod two_points_interpolation {
    use super::*;

    #[derive(Debug, Clone, Copy)]
    pub struct LinearVarietyCoefficients {
        pub alpha: f64,
        pub beta: f64,
        pub is_problem_well_posed: bool,
    }

    #[derive(Debug, Clone, Copy)]
    pub struct ParametricLinearManifold {
        pub alpha_x: f64,
        pub beta_x: f64,
        pub alpha_y: f64,
        pub beta_y: f64,
        pub is_problem_well_posed: bool,
    }

    #[derive(Debug, Clone, Copy)]
    pub struct ExponentialVarietyCoefficients {
        pub gamma: f64,
        pub chi: f64,
        pub psi: f64,
        pub fi: f64,
    }

    pub fn linear_image(coefficients: LinearVarietyCoefficients, x: f64) -> f64 {
        coefficients.alpha * x + coefficients.beta
    }

    pub fn linear_ante_image(coefficients: LinearVarietyCoefficients, y: f64) -> f64 {
        let c = 1.0 / coefficients.alpha;
        let d = -coefficients.beta / coefficients.alpha;
        c * y + d
    }

    pub fn linear(left: Couple, right: Couple) -> LinearVarietyCoefficients {
        let x0 = left.argument;
        let x1 = right.argument;
        let y0 = left.image;
        let y1 = right.image;

        if (x1 - x0).abs() < 1.0e-12 {
            return LinearVarietyCoefficients {
                alpha: f64::NAN,
                beta: f64::NAN,
                is_problem_well_posed: false,
            };
        }
        let alpha = (y1 - y0) / (x1 - x0);
        let beta = y0 - x0 * alpha;
        LinearVarietyCoefficients {
            alpha,
            beta,
            is_problem_well_posed: true,
        }
    }

    pub fn linear_parametric(left: Couple, right: Couple) -> ParametricLinearManifold {
        let x0 = left.argument;
        let x1 = right.argument;
        let y0 = left.image;
        let y1 = right.image;

        if (x1 - x0).abs() < 1.0e-12 && (y1 - y0).abs() < 1.0e-12 {
            return ParametricLinearManifold {
                alpha_x: f64::NAN,
                beta_x: f64::NAN,
                alpha_y: f64::NAN,
                beta_y: f64::NAN,
                is_problem_well_posed: false,
            };
        }
        if (x1 - x0).abs() < 1.0e-12 {
            return ParametricLinearManifold {
                alpha_x: 0.0,
                beta_x: x0,
                alpha_y: 1.0,
                beta_y: 0.0,
                is_problem_well_posed: true,
            };
        }
        ParametricLinearManifold {
            alpha_x: 1.0,
            beta_x: 0.0,
            alpha_y: (y1 - y0) / (x1 - x0),
            beta_y: y0 - x0 * ((y1 - y0) / (x1 - x0)),
            is_problem_well_posed: true,
        }
    }

    pub fn parametric_linear_image(
        parametric_layout: ParametricLinearManifold,
        independent_parameter: f64,
    ) -> Option<[f64; 2]> {
        if !parametric_layout.is_problem_well_posed {
            return None;
        }
        let x = parametric_layout.alpha_x * independent_parameter + parametric_layout.beta_x;
        let y = parametric_layout.alpha_y * independent_parameter + parametric_layout.beta_y;
        Some([x, y])
    }

    pub fn parametric_linear_ante_image(
        parametric_layout: ParametricLinearManifold,
        x0: f64,
        y0: f64,
        x1: f64,
        y1: f64,
    ) -> Option<[f64; 2]> {
        if !parametric_layout.is_problem_well_posed {
            return None;
        }
        let mut mat = RealMatrix::new(2, 2);
        let _ = mat.insert(parametric_layout.alpha_x, 0, 0);
        let _ = mat.insert(parametric_layout.beta_x, 0, 1);
        let _ = mat.insert(parametric_layout.alpha_y, 1, 0);
        let _ = mat.insert(parametric_layout.beta_y, 1, 1);

        let (pullback_alpha, pullback_beta) = match (|| {
            mat.show(4);
            if mat.get_at(0, 0).unwrap_or(1.0).abs() < 1e-20
                && mat.get_at(1, 1).unwrap_or(1.0).abs() < 1e-20
            {
                Ok((y0, y1))
            } else if (mat.get_at(0, 0).unwrap_or(0.0) - 1.0).abs() < 1e-20 {
                Ok((x0, x1))
            } else {
                Err(Crash::new("DEBUG: unknown matrix layout."))
            }
        })() {
            Ok(pair) => pair,
            Err(_) => {
                println!("\n\t from inside: catch( Crash curExcp)");
                (x0, x1)
            }
        };

        Some([pullback_alpha, pullback_beta])
    }

    pub fn log_linear_image(coefficients: ExponentialVarietyCoefficients, x: f64) -> Result<f64, Domain> {
        let inner = (x - coefficients.psi) / coefficients.fi;
        let pow_val = pow_f64(coefficients.chi, inner)?;
        Ok(coefficients.gamma * pow_val)
    }

    pub fn log_linear_ante_image(coefficients: ExponentialVarietyCoefficients, y: f64) -> Result<f64, Domain> {
        let log_num = ln(y / coefficients.gamma)?;
        let log_den = ln(coefficients.chi)?;
        let log_base_chi = log_num / log_den;
        Ok(coefficients.fi * log_base_chi + coefficients.psi)
    }

    pub fn log_linear(left: Couple, right: Couple) -> Result<ExponentialVarietyCoefficients, Domain> {
        let x0 = left.argument;
        let x1 = right.argument;
        let y0 = left.image;
        let y1 = right.image;

        if (x1 - x0).abs() < 1.0e-12 {
            return Err(1);
        }
        if left.image.abs() < 1.0e-12 {
            return Err(1);
        }

        Ok(ExponentialVarietyCoefficients {
            gamma: y0,
            chi: y1 / y0,
            psi: x0,
            fi: x1 - x0,
        })
    }
}

pub mod newton_raphson {
    use super::*;

    pub type Fp = fn(f64) -> f64;

    pub fn f1(x: f64, f: Fp, dx: f64) -> f64 {
        (f(x + dx) - f(x)) / dx
    }

    pub fn nr(xn: f64, f: Fp, dx: f64) -> f64 {
        xn - f(xn) / f1(xn, f, dx)
    }

    pub fn newton_raphson(x0: f64, f: Fp, dx: f64, max_steps: u16, epsilon: f64) -> f64 {
        let mut steps = 0;
        let mut x = x0;
        while f(x).abs() > epsilon && steps < max_steps {
            x = nr(x, f, dx);
            steps += 1;
        }
        x
    }
}

// =========================================================================
// UNIT TESTS MODULE
// =========================================================================
#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::{FRAC_PI_2, FRAC_PI_3, FRAC_PI_4, PI as STD_PI};
    use two_points_interpolation::*;
    use newton_raphson::*;

    const EPSILON: f64 = 1.0e-9;

    fn assert_approx_eq(val: f64, expected: f64) {
        assert!(
            (val - expected).abs() < EPSILON,
            "Expected {}, got {}",
            expected,
            val
        );
    }

    #[test]
    fn test_basic_real_helpers() {
        assert_approx_eq(fabs(-7.25), 7.25);
        assert_approx_eq(fabs(3.5), 3.5);

        assert_approx_eq(fact(0), 1.0);
        assert_approx_eq(fact(1), 1.0);
        assert_approx_eq(fact(5), 120.0);

        assert!(!is_odd(0));
        assert!(is_odd(1));
        assert!(!is_odd(2));
        assert!(is_odd(3));

        assert_approx_eq(nat_pow(2.0, 0), 1.0);
        assert_approx_eq(nat_pow(2.0, 5), 32.0);
        assert_approx_eq(nat_pow(-3.0, 3), -27.0);

        assert_approx_eq(general_rounder(4.0 + 1e-18), 4.0);
        assert_approx_eq(general_rounder(4.0 - 1e-18), 4.0);
    }

    #[test]
    fn test_pow_ln_exp_and_domain_errors() {
        assert_approx_eq(pow_f64(4.0, 0.5).unwrap(), 2.0);
        assert_approx_eq(pow_f64(2.0, 3.0).unwrap(), 8.0);
        assert!(pow_f64(0.0, 2.0).is_err());

        assert_approx_eq(exp(0.0), 1.0);
        assert_approx_eq(exp(1.0), std::f64::consts::E);
        assert_approx_eq( STD_PI.exp() / STD_PI * STD_PI , 23.140692632779267); // sanity check via e^PI
        assert_approx_eq(ln(1.0).unwrap(), 0.0);
        assert_approx_eq(ln(exp(2.5)).unwrap(), 2.5);
        assert!(ln(0.0).is_err());
    }

    #[test]
    fn test_trig_and_hyperbolic_functions() {
        let reduced = traslatore_dominio_seni(-FRAC_PI_3);
        assert_approx_eq(reduced, 2.0 * STD_PI - FRAC_PI_3);

        assert_approx_eq(sin_f64(FRAC_PI_3), 0.75_f64.sqrt());
        assert_approx_eq(cos_f64(FRAC_PI_3), 0.5);
        assert_approx_eq(tan_f64(FRAC_PI_4).unwrap(), 1.0);
        assert!(tan_f64(FRAC_PI_2).is_ok());

        assert_approx_eq(arctan(1.0), FRAC_PI_4);
        assert_approx_eq(arctan(-1.0), -FRAC_PI_4);

        assert_approx_eq(sinh(0.0), 0.0);
        assert_approx_eq(cosh(0.0), 1.0);
        assert_approx_eq(tanh(0.0), 0.0);
        assert_approx_eq(cosh(1.5).powi(2) - sinh(1.5).powi(2), 1.0);
    }

    #[test]
    fn test_linear_and_log_linear_interpolation() {
        let p0 = Couple { argument: 0.0, image: 2.0 };
        let p1 = Couple { argument: 4.0, image: 10.0 };

        let coeffs = linear(p0, p1);
        assert!(coeffs.is_problem_well_posed);
        assert_approx_eq(coeffs.alpha, 2.0);
        assert_approx_eq(coeffs.beta, 2.0);
        assert_approx_eq(linear_image(coeffs, 3.0), 8.0);
        assert_approx_eq(linear_ante_image(coeffs, 8.0), 3.0);

        let degenerate = linear(p0, p0);
        assert!(!degenerate.is_problem_well_posed);

        let e0 = Couple { argument: 0.0, image: 1.0 };
        let e1 = Couple { argument: 1.0, image: 2.718281828459045 };
        let exp_coeffs = log_linear(e0, e1).unwrap();
        let y_at_2 = log_linear_image(exp_coeffs, 2.0).unwrap();
        assert_approx_eq(y_at_2, 2.0_f64.exp());
        let x_back = log_linear_ante_image(exp_coeffs, y_at_2).unwrap();
        assert_approx_eq(x_back, 2.0);
    }

    #[test]
    fn test_newton_raphson_sqrt2() {
        fn f(x: f64) -> f64 {
            x * x - 2.0
        }

        let root = newton_raphson(1.5, f, 1e-7, 50, 1e-12);
        assert_approx_eq(root, 2.0_f64.sqrt());
    }
}