/// Calculates the great-circle distance between two points in nautical miles.
pub fn distance_nm(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    let r = 3440.065; // mean Earth radius in nautical miles, setting the scale from radians to nm.
    let dlat = (lat2 - lat1).to_radians(); // north-south angle difference in radians, since trig functions expect radians.
    let dlon = (lon2 - lon1).to_radians(); // east-west angle difference in radians, before latitude narrows parallel spacing.

    let a = (dlat / 2.0).sin() * (dlat / 2.0).sin() // take half of the isosceles triangle Earth-center angle, since we cut it into two rect triangles.
          + lat1.to_radians().cos() * lat2.to_radians().cos() // account for meridians converging as you move away from the equator toward the poles.
          * (dlon / 2.0).sin() * (dlon / 2.0).sin(); // NOTE: your snippet had '-' here; '*' is needed so longitude shift scales by cos(lat1)*cos(lat2).

    let a_clamped = a.clamp(0.0, 1.0); // guard against floating-point overshoot past [0.0, 1.0] near zero or antipodal distance.
    let c = 2.0 * a_clamped.sqrt().atan2((1.0 - a_clamped).sqrt()); //(1-sin^2(alpha/2))^(1/2)==cos(alpha/2) — atan2 recovers full central angle c cleanly.

    r * c // convert central angle c (in radians) along the great circle into nautical miles.
}

/// Calculates the initial true bearing (azimuth) from point 1 to point 2 in degrees [0, 360).
pub fn bearing_deg(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    // East-West component (y): longitude difference weighted by target latitude's parallel radius (cos lat2).
    let y = (lon2 - lon1).to_radians().sin() * lat2.to_radians().cos();

    // North-South component (x): spherical law of cosines projection onto the local meridian (North vector).
    // Note: your snippet split this across lines with a '-' operator; subtracting accounts for meridian tilt toward the pole.
    let x = lat1.to_radians().cos() * lat2.to_radians().sin()
          - lat1.to_radians().sin() * lat2.to_radians().cos() * (lon2 - lon1).to_radians().cos();

    // atan2(y, x) computes the angle of vector (x, y) from true North in radians, converted here to [-180, +180] degrees.
    let mut brg = y.atan2(x).to_degrees();

    // Normalize negative angles [-180, 0) into standard compass azimuths [0, 360).
    if brg < 0.0 {
        brg += 360.0;
    }
    brg
}

#[cfg(test)]
#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;

    const R_NM: f64 = 3440.065;

    fn assert_approx_eq(actual: f64, expected: f64, tol: f64) {
        assert!(!actual.is_nan(), "expected non-NaN value, got NaN");
        assert!(actual.is_finite(), "expected finite value, got {actual}");
        assert!(
            (actual - expected).abs() <= tol,
            "expected {expected} ± {tol}, got {actual}"
        );
    }

    fn assert_bearing_approx(actual: f64, expected: f64, tol: f64) {
        assert!(!actual.is_nan(), "expected non-NaN bearing, got NaN");
        assert!(actual.is_finite(), "expected finite bearing, got {actual}");
        assert!(
            (0.0..360.0).contains(&actual),
            "expected bearing in [0, 360), got {actual}"
        );
        assert!(
            (actual - expected).abs() <= tol,
            "expected {expected} ± {tol} deg, got {actual} deg"
        );
    }

    #[test]
    fn identical_points_return_zero_and_no_nan() {
        let cases = [
            (0.0, 0.0),
            (46.4983, 11.3548),   // Bolzano
            (34.9054, -117.8836), // Edwards AFB (KEDW)
            (90.0, 45.0),         // North Pole
            (-90.0, -120.0),      // South Pole
        ];

        for (lat, lon) in cases {
            let d = distance_nm(lat, lon, lat, lon);
            assert!(!d.is_nan(), "NaN for identical point ({lat}, {lon})");
            assert_eq!(d, 0.0, "expected 0.0 nm for identical point ({lat}, {lon})");
        }
    }

    #[test]
    fn short_distances_are_finite_and_accurate() {
        // KEDW (Edwards AFB) to KMHV (Mojave): exact great-circle distance is ~16.095 nm
        let d_mojave = distance_nm(34.9054, -117.8836, 35.0594, -118.1514);
        assert_approx_eq(d_mojave, 16.095, 0.01);

        // Small delta (~0.001 deg latitude shift is ~0.06 nm)
        let d_tiny = distance_nm(46.5000, 11.3500, 46.5010, 11.3500);
        assert!(!d_tiny.is_nan());
        assert!(d_tiny > 0.05 && d_tiny < 0.07, "unexpected tiny distance: {d_tiny}");
    }

    #[test]
    fn antipodal_points_do_not_produce_nan() {
        let expected_half_circumference = PI * R_NM;

        let antipodal_pairs = [
            (0.0, 0.0, 0.0, 180.0),
            (46.4983, 11.3548, -46.4983, -168.6452),
            (34.9054, -117.8836, -34.9054, 62.1164),
            (90.0, 0.0, -90.0, 180.0),
        ];

        for (lat1, lon1, lat2, lon2) in antipodal_pairs {
            let d = distance_nm(lat1, lon1, lat2, lon2);
            assert!(!d.is_nan(), "NaN for antipodal pair ({lat1}, {lon1}) -> ({lat2}, {lon2})");
            assert_approx_eq(d, expected_half_circumference, 1e-4);
        }
    }

    #[test]
    fn cardinal_directions_from_equator_and_meridian() {
        assert_bearing_approx(bearing_deg(0.0, 0.0, 10.0, 0.0), 0.0, 1e-6);
        assert_bearing_approx(bearing_deg(0.0, 0.0, 0.0, 10.0), 90.0, 1e-6);
        assert_bearing_approx(bearing_deg(10.0, 0.0, 0.0, 0.0), 180.0, 1e-6);
        assert_bearing_approx(bearing_deg(0.0, 10.0, 0.0, 0.0), 270.0, 1e-6);
    }

    #[test]
    fn zero_and_360_wrap_around() {
        // Slightly west of due North wraps correctly to ~359.61 deg
        let brg_west_of_north = bearing_deg(46.5000, 11.3500, 46.6000, 11.3490);
        assert_bearing_approx(brg_west_of_north, 359.606, 0.01);

        // Antimeridian crossings on equator
        assert_bearing_approx(bearing_deg(0.0, 179.0, 0.0, -179.0), 90.0, 1e-6);
        assert_bearing_approx(bearing_deg(0.0, -179.0, 0.0, 179.0), 270.0, 1e-6);
    }

    #[test]
    fn identical_points_do_not_produce_nan() {
        let points = [
            (0.0, 0.0),
            (46.4983, 11.3548),   // Bolzano
            (34.9054, -117.8836), // KEDW
            (90.0, 0.0),          // North Pole
            (-90.0, 0.0),         // South Pole
        ];

        for (lat, lon) in points {
            let brg = bearing_deg(lat, lon, lat, lon);
            assert!(!brg.is_nan(), "got NaN bearing for identical point ({lat}, {lon})");
            assert!(brg.is_finite(), "got non-finite bearing for ({lat}, {lon}): {brg}");
            assert!(
                (0.0..360.0).contains(&brg),
                "expected bearing in [0, 360) for ({lat}, {lon}), got {brg}"
            );
        }
    }
}