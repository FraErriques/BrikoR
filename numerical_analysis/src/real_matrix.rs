//  \class  Numerics::RealMatrix
//  \brief  a Linear Algebra class
//  \author F. Erriques (Translated to Rust)
//  \since  Thu Dec 27 16:27:37 CET 2001 (Original) then Translated to Rust.

use std::fs::File;
use std::io::{self, BufRead, BufReader, Write};

pub struct RealMatrix {
    rows: usize,
    cols: usize,
    m: Vec<Vec<f64>>,
}

impl RealMatrix {
    //   Constructors and Destructors   BEGIN
    
    // fill with zeroes
    pub fn new(rows: usize, cols: usize) -> Self {
        let m = vec![vec![0.0; cols]; rows];
        RealMatrix { rows, cols, m }
    }

    // validate and load from file
    pub fn from_file(rows: usize, cols: usize, path: &str) -> Result<Self, String> {
        let mut mat = RealMatrix::new(rows, cols);
        if !mat.validate(path)? {
            return Err("suggested dimensions (rows, cols) are inconsistent with the matrix contained in the data file".to_string());
        }
        mat.readfile(path).map_err(|e| e.to_string())?;
        Ok(mat)
    }

    // create in RAM and, if desired, dump on a file (path == None means "no dump desired")
    pub fn new_with_init(rows: usize, cols: usize, randomized: bool, path: Option<&str>) -> Result<Self, io::Error> {
        let mut mat = RealMatrix::new(rows, cols);
        if randomized {
            mat.generator();
        } else {
            mat.input();
        }
        if let Some(p) = path {
            mat.writefile(p)?;
        }
        Ok(mat)
    }

    // Constructors and Destructors   END
}

// Copy implementation (equivalent to Copy Constructor)
impl Clone for RealMatrix {
    fn clone(&self) -> Self {
        RealMatrix {
            rows: self.rows,
            cols: self.cols,
            m: self.m.clone(),
        }
    }
}

impl RealMatrix {
    // algorithms   BEGIN

    pub fn det_with_copy(&self) -> Result<(f64, RealMatrix), String> {
        if self.rows != self.cols {
            return Err("determinant only on square matrices".to_string());
        }
        let n = self.rows;
        let mut copy = self.clone();

        for row in 1..n {
            for xrow in 0..row {
                let k = -copy.m[row][xrow] / copy.m[xrow][xrow];
                for col in 0..n {
                    copy.m[row][col] += k * copy.m[xrow][col];
                }
            }
        }

        let mut det_val = 1.0;
        for index in 0..n {
            det_val *= copy.m[index][index];
        }
        if n == 0 {
            return Err("\nzero-size matrix is NO NUMBER\n".to_string());
        }
        Ok((det_val, copy))
    }

    pub fn det(&self) -> Result<f64, String> {
        if self.rows != self.cols {
            return Err("determinant only on square matrices".to_string());
        }
        let n = self.rows;
        let mut copy = self.clone();

        for row in 1..n {
            for xrow in 0..row {
                let k = -copy.m[row][xrow] / copy.m[xrow][xrow];
                for col in 0..n {
                    copy.m[row][col] += k * copy.m[xrow][col];
                }
            }
        }

        let mut det_val = 1.0;
        for index in 0..n {
            det_val *= copy.m[index][index];
        }
        if n == 0 {
            return Err("\nzero-size matrix is NO NUMBER\n".to_string());
        }
        Ok(det_val)
    }

    // transpose a matrix
    pub fn transpose(&self) -> RealMatrix {
        let mut copy = RealMatrix::new(self.cols, self.rows);
        for row in 0..self.rows {
            for col in 0..self.cols {
                copy.m[col][row] = self.m[row][col];
            }
        }
        copy
    }

    // the scalar product between vectors (isomorphic obviously)
    pub fn scalar(&self, first: &[f64], second: &[f64]) -> f64 {
        let mut res = 0.0;
        for index in 0..first.len() {
            res += first[index] * second[index];
        }
        res
    }

    pub fn multiply(&self, second: &RealMatrix) -> Result<RealMatrix, String> {
        if self.cols != second.rows {
            return Err("incompatible indexes for product".to_string());
        }
        let trasp_second = second.transpose();
        let mut res = RealMatrix::new(self.rows, second.cols);
        for r_a in 0..self.rows {
            for r_b in 0..second.cols {
                res.m[r_a][r_b] = self.scalar(&self.m[r_a], &trasp_second.m[r_b]);
            }
        }
        Ok(res)
    }

    pub fn add(&self, second: &RealMatrix) -> Result<RealMatrix, String> {
        if self.rows != second.rows || self.cols != second.cols {
            return Err("incompatible indexes for sum".to_string());
        }
        let mut res = RealMatrix::new(self.rows, self.cols);
        for r_a in 0..self.rows {
            for r_b in 0..self.cols {
                res.m[r_a][r_b] = self.m[r_a][r_b] + second.m[r_a][r_b];
            }
        }
        Ok(res)
    }

    pub fn sub(&self, second: &RealMatrix) -> Result<RealMatrix, String> {
        if self.rows != second.rows || self.cols != second.cols {
            return Err("incompatible indexes for sum".to_string());
        }
        let mut res = RealMatrix::new(self.rows, self.cols);
        for r_a in 0..self.rows {
            for r_b in 0..self.cols {
                res.m[r_a][r_b] = self.m[r_a][r_b] - second.m[r_a][r_b];
            }
        }
        Ok(res)
    }

    pub fn div(&self, second: &RealMatrix) -> Result<RealMatrix, String> {
        if second.rows != second.cols {
            return Err("the matrix to be inverted must be square".to_string());
        }
        if self.cols != second.rows {
            return Err("indexes are incompatible for division; must be: [a][n]*[n][n]".to_string());
        }
        let inverse = second.inverse()?;
        let res = self.multiply(&inverse)?;
        Ok(res)
    }

    pub fn equals(&self, second: &RealMatrix) -> bool {
        const EPSILON: f64 = 1.0e-12;
        if self.rows != second.rows || self.cols != second.cols {
            return false;
        }
        for row in 0..self.rows {
            for col in 0..self.cols {
                if (self.m[row][col] - second.m[row][col]).abs() > EPSILON {
                    return false;
                }
            }
        }
        true
    }

    pub fn reductor(&self, i: usize, j: usize, smaller: &mut RealMatrix) {
        let mut row_smaller = 0;
        for row_this in 0..self.rows {
            if row_this == i {
                continue;
            }
            let mut col_smaller = 0;
            for col_this in 0..self.cols {
                if col_this == j {
                    continue;
                }
                smaller.m[row_smaller][col_smaller] = self.m[row_this][col_this];
                col_smaller += 1;
            }
            row_smaller += 1;
        }
    }

    pub fn inverse(&self) -> Result<RealMatrix, String> {
        if self.rows != self.cols {
            return Err("only square matrices can be inverted (if non singular)".to_string());
        }
        let n = self.rows;
        let mut cof = RealMatrix::new(n, n);
        let mut smaller = RealMatrix::new(n - 1, n - 1);

        for row in 0..n {
            for col in 0..n {
                self.reductor(row, col, &mut smaller);
                let coefficient = (-1.0_f64).powi((row + 1 + col + 1) as i32);
                cof.m[row][col] = coefficient * smaller.det()?;
            }
        }

        let trasp_cof = cof.transpose();
        let det_orig = self.det()?;
        if 1e-18 > det_orig.abs() || det_orig.is_nan() {
            return Err("a square matrix can be inverted only if NON SINGULAR".to_string());
        }
        let mut result_mat = trasp_cof;
        for row in 0..n {
            for col in 0..n {
                result_mat.m[row][col] /= det_orig;
            }
        }
        Ok(result_mat)
    }
    // algorithms  END

    // input, output and memory management  BEGIN
    pub fn show(&self, set_precision: usize) {
        let precision = if set_precision > 20 { 20 } else { set_precision };
        println!("\n\n");
        for row in 0..self.rows {
            for col in 0..self.cols {
                print!("\t{:.*}", precision, self.m[row][col]);
                if col == self.cols - 1 {
                    println!();
                }
            }
        }
    }

    pub fn input(&mut self) {
        let stdin = io::stdin();
        let mut reader = stdin.lock();
        for row in 0..self.rows {
            for col in 0..self.cols {
                print!("Enter element[{}][{}]\t", row, col);
                io::stdout().flush().unwrap();
                let mut input_text = String::new();
                reader.read_line(&mut input_text).unwrap();
                if let Ok(val) = input_text.trim().parse::<f64>() {
                    self.m[row][col] = val;
                }
            }
        }
    }

    pub fn insert(&mut self, what: f64, row: usize, col: usize) -> bool {
        if row >= self.rows || col >= self.cols {
            return false;
        }
        self.m[row][col] = what;
        true
    }

    pub fn get_at(&self, row: usize, col: usize) -> Result<f64, String> {
        if row >= self.rows || col >= self.cols {
            return Err("the required position is not present in the matrix.".to_string());
        }
        Ok(self.m[row][col])
    }

    pub fn readfile(&mut self, path: &str) -> Result<(), io::Error> {
        let file = File::open(path)?;
        let reader = BufReader::new(file);
        let mut tokens = Vec::new();

        for line in reader.lines() {
            let line = line?;
            for token in line.split_whitespace() {
                tokens.push(token.to_string());
            }
        }

        let mut token_idx = 0;
        for row in 0..self.rows {
            for col in 0..self.cols {
                if token_idx < tokens.len() {
                    if let Ok(val) = tokens[token_idx].parse::<f64>() {
                        self.m[row][col] = val;
                    }
                    token_idx += 1;
                }
            }
        }
        Ok(())
    }

    pub fn validate(&self, path: &str) -> Result<bool, String> {
        let file = File::open(path).map_err(|e| e.to_string())?;
        let reader = BufReader::new(file);

        let mut elements = 0;
        for line in reader.lines() {
            let line = line.map_err(|e| e.to_string())?;
            for token in line.split_whitespace() {
                if token == "i" {
                    return Err("a Complex file was passed to a real instance: exit!".to_string());
                }
                elements += 1;
                if elements >= self.rows * self.cols {
                    break;
                }
            }
            if elements >= self.rows * self.cols {
                break;
            }
        }

        if elements != self.rows * self.cols {
            return Ok(false);
        }
        Ok(true)
    }

    pub fn writefile(&self, path: &str) -> Result<(), io::Error> {
        let mut file = File::create(path)?;
        for row in 0..self.rows {
            for col in 0..self.cols {
                write!(file, "{}", self.m[row][col])?;
                if col == self.cols - 1 {
                    writeln!(file)?;
                } else {
                    write!(file, "\t")?;
                }
            }
        }
        Ok(())
    }

    pub fn generator(&mut self) {
        let rand_reductor = 9.0 / (rand::random::<f64>() + 1.0);
        for row in 0..self.rows {
            for col in 0..self.cols {
                self.m[row][col] = rand::random::<f64>() * rand_reductor;
            }
        }
    }
}

// =========================================================================
// UNIT TESTS MODULE
// =========================================================================
#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn create_test_matrix_2x2(a: f64, b: f64, c: f64, d: f64) -> RealMatrix {
        let mut mat = RealMatrix::new(2, 2);
        mat.insert(a, 0, 0);
        mat.insert(b, 0, 1);
        mat.insert(c, 1, 0);
        mat.insert(d, 1, 1);
        mat
    }

    #[test]
    fn test_new_and_insert() {
        let mut mat = RealMatrix::new(2, 3);
        assert_eq!(mat.get_at(0, 0).unwrap(), 0.0);
        assert!(mat.insert(5.5, 1, 2));
        assert_eq!(mat.get_at(1, 2).unwrap(), 5.5);
        assert!(!mat.insert(1.0, 2, 3)); // Out of bounds
    }

    #[test]
    fn test_transpose() {
        let mut mat = RealMatrix::new(2, 3);
        mat.insert(1.0, 0, 0);
        mat.insert(2.0, 0, 1);
        mat.insert(3.0, 0, 2);
        mat.insert(4.0, 1, 0);
        mat.insert(5.0, 1, 1);
        mat.insert(6.0, 1, 2);

        let trasp = mat.transpose();
        assert_eq!(trasp.rows, 3);
        assert_eq!(trasp.cols, 2);
        assert_eq!(trasp.get_at(0, 1).unwrap(), 4.0);
        assert_eq!(trasp.get_at(2, 1).unwrap(), 6.0);
    }

    #[test]
    fn test_add_and_sub() {
        let a = create_test_matrix_2x2(1.0, 2.0, 3.0, 4.0);
        let b = create_test_matrix_2x2(5.0, 6.0, 7.0, 8.0);

        let sum = a.add(&b).unwrap();
        let expected_sum = create_test_matrix_2x2(6.0, 8.0, 10.0, 12.0);
        assert!(sum.equals(&expected_sum));

        let diff = b.sub(&a).unwrap();
        let expected_diff = create_test_matrix_2x2(4.0, 4.0, 4.0, 4.0);
        assert!(diff.equals(&expected_diff));
    }

    #[test]
    fn test_multiply() {
        let a = create_test_matrix_2x2(1.0, 2.0, 3.0, 4.0);
        let b = create_test_matrix_2x2(2.0, 0.0, 1.0, 2.0);

        let prod = a.multiply(&b).unwrap();
        // [1*2 + 2*1, 1*0 + 2*2] = [4, 4]
        // [3*2 + 4*1, 3*0 + 4*2] = [10, 8]
        let expected = create_test_matrix_2x2(4.0, 4.0, 10.0, 8.0);
        assert!(prod.equals(&expected));
    }

    #[test]
    fn test_determinant() {
        let mat = create_test_matrix_2x2(4.0, 6.0, 3.0, 8.0);
        // det = (4*8) - (6*3) = 32 - 18 = 14
        let det_val = mat.det().unwrap();
        assert!((det_val - 14.0).abs() < 1e-9);
    }

    #[test]
    fn test_inverse_and_division() {
        let a = create_test_matrix_2x2(4.0, 7.0, 2.0, 6.0);
        let inv_a = a.inverse().unwrap();

        // A * A^-1 should equal Identity matrix
        let identity_candidate = a.multiply(&inv_a).unwrap();
        let identity_expected = create_test_matrix_2x2(1.0, 0.0, 0.0, 1.0);
        assert!(identity_candidate.equals(&identity_expected));

        // Division: A / A should equal Identity
        let div_result = a.div(&a).unwrap();
        assert!(div_result.equals(&identity_expected));
    }

    #[test]
    fn test_file_io_roundtrip() {
        let mut temp_path = std::env::temp_dir();
        temp_path.push("test_matrix_io.txt");
        let path_str = temp_path.to_str().unwrap();

        let original = create_test_matrix_2x2(1.5, 2.5, -3.5, 4.25);
        original.writefile(path_str).expect("Failed to write test file");

        let loaded = RealMatrix::from_file(2, 2, path_str).expect("Failed to load test file");
        assert!(original.equals(&loaded));

        // Cleanup
        let _ = fs::remove_file(temp_path);
    }
}