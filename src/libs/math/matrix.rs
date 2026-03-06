#[derive(Clone, PartialEq)]
#[allow(dead_code)]
pub struct Matrix {
    mat: Vec<Vec<f32>>,
}

impl std::fmt::Display for Matrix {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for vec in self.mat.iter() {
            match write!(f, "[ ") {
                Ok(_) => {}
                Err(e) => return Err(e),
            }

            for ele in vec {
                match write!(f, "{} ", ele) {
                    Ok(_) => {}
                    Err(e) => return Err(e),
                }
            }

            match writeln!(f, "]") {
                Ok(_) => {}
                Err(e) => return Err(e),
            }
        }
        Ok(())
    }
}

#[allow(dead_code)]
impl Matrix {
    /// Constructs a Matrix from a Vec<Vec<f32>>.
    pub fn from_vec(mat: Vec<Vec<f32>>) -> Result<Self, String> {
        let m = if !mat.is_empty() { mat[0].len() } else { 0 };
        for row in &mat {
            if row.len() != m {
                return Err("All rows must have the same length".into());
            }
        }
        Ok(Matrix { mat })
    }

    /// Creates a matrix filled with zeros.
    pub fn zeros(rows: usize, cols: usize) -> Self {
        Matrix {
            mat: vec![vec![0.0; cols]; rows],
        }
    }

    /// Creates an identity matrix.
    pub fn identity(size: usize) -> Self {
        let mut mat = vec![vec![0.0; size]; size];
        for i in 0..size {
            mat[i][i] = 1.0;
        }
        Matrix {
            mat,
        }
    }

    /// Returns number of rows and columns (rows, cols).
    pub fn shape(&self) -> (usize, usize) {
        let rows = self.mat.len();
        let cols = if rows > 0 { self.mat[0].len() } else { 0 };
        (rows, cols)
    }

    /// Returns a reference to the underlying matrix as a slice.
    pub fn as_slice(&self) -> &[Vec<f32>] {
        &self.mat
    }

    /// Returns a mutable reference.
    pub fn as_mut_slice(&mut self) -> &mut [Vec<f32>] {
        &mut self.mat
    }

    /// Matrix multiplication (`dot` product).
    /// Mathematical representation: other . self
    pub fn dot(&self, other: &Matrix) -> Result<Matrix, String> {
        let (n, m) = self.shape();
        let (bm, p) = other.shape();

        if n == 0 || bm == 0 {
            return Err("Input matrices must not be empty".into());
        }
        if m != bm {
            return Err("Invalid matrix dimensions for dot product".into());
        }
        let mut result = vec![vec![0.0; p]; n];
        for i in 0..n {
            for j in 0..p {
                for k in 0..m {
                    result[i][j] += self.mat[i][k] * other.mat[k][j];
                }
            }
        }
        Matrix::from_vec(result)
    }

    /// Matrix addition.
    pub fn add(&self, other: &Matrix) -> Result<Matrix, String> {
        let (n, m) = self.shape();
        let (bn, bm) = other.shape();
        if n != bn || m != bm {
            return Err("Matrix dimensions must match for addition.".into());
        }
        let mut result = vec![vec![0.0; m]; n];
        for i in 0..n {
            for j in 0..m {
                result[i][j] = self.mat[i][j] + other.mat[i][j];
            }
        }
        Ok(Matrix { mat: result })
    }

    /// Matrix transpose.
    pub fn transpose(&self) -> Matrix {
        let (rows, cols) = self.shape();
        let mut transposed = vec![vec![0.0; rows]; cols];
        for i in 0..rows {
            for j in 0..cols {
                transposed[j][i] = self.mat[i][j];
            }
        }
        Matrix { mat: transposed }
    }
}

#[allow(dead_code)]
pub mod vector_based {
    /// Computes the dot product of two matrices that's represented by vectors.
    /// The order is b.a
    /// Both matrices must have the same dimensions; the output is a new vector respresenting the
    /// result of the operation.
    pub fn dot(b: &Vec<Vec<f32>>, a: &Vec<Vec<f32>>) -> Result<Vec<Vec<f32>>, String> {
        let n = a.len();
        if n == 0 || b.len() == 0 {
            return Err("Input matrices must not be empty".into());
        }
        let m = a[0].len();
        let p = b[0].len();
        if m != b.len() {
            return Err("Invalid matrix dimensions for dot product".into());
        }
        // Check dimensions validity
        for row in a.iter() {
            if row.len() != m {
                return Err("All rows in matrix a must have the same length".into());
            }
        }
        for row in b.iter() {
            if row.len() != p {
                return Err("All rows in matrix b must have the same length".into());
            }
        }
        let mut result = vec![vec![0.0; p]; n];
        for i in 0..n {
            for j in 0..p {
                for k in 0..m {
                    result[i][j] += a[i][k] * b[k][j];
                }
            }
        }
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::Matrix;

    #[test]
    fn test_from_vec_and_shape() {
        let m = Matrix::from_vec(vec![vec![1.0, 2.0], vec![3.0, 4.0]]).unwrap();
        assert_eq!(m.shape(), (2, 2));
        assert_eq!(m.as_slice()[0][1], 2.0);
    }

    #[test]
    fn test_from_vec_invalid() {
        let m = Matrix::from_vec(vec![vec![1.0, 2.0], vec![3.0]]);
        assert!(m.is_err());
    }

    #[test]
    fn test_zeros() {
        let z = Matrix::zeros(2, 3);
        assert_eq!(z.shape(), (2, 3));
        assert!(z.as_slice().iter().all(|row| row.iter().all(|&x| x == 0.0)));
    }

    #[test]
    fn test_identity() {
        let z = Matrix::identity(3);
        assert_eq!(z.shape(), (3, 3));
        assert_eq!(z.as_slice(), &vec![vec![1.0, 0.0, 0.0], vec![0.0, 1.0, 0.0], vec![0.0, 0.0, 1.0]]);
    }

    #[test]
    fn test_add() {
        let a = Matrix::from_vec(vec![vec![1.0, 2.0], vec![3.0, 4.0]]).unwrap();
        let b = Matrix::from_vec(vec![vec![5.0, 6.0], vec![7.0, 8.0]]).unwrap();
        let c = a.add(&b).unwrap();
        assert_eq!(c.as_slice(), &vec![vec![6.0, 8.0], vec![10.0, 12.0]]);
    }

    #[test]
    fn test_add_invalid_dimensions() {
        let a = Matrix::from_vec(vec![vec![1.0, 2.0]]).unwrap();
        let b = Matrix::from_vec(vec![vec![3.0], vec![4.0]]).unwrap();
        assert!(a.add(&b).is_err());
    }

    #[test]
    fn test_dot() {
        let b = Matrix::from_vec(vec![vec![1.0, 4.0], vec![2.0, 5.0], vec![3.0, 6.0]]).unwrap();
        let a = Matrix::from_vec(vec![vec![7.0, 9.0, 11.0], vec![8.0, 10.0, 12.0]]).unwrap();
        let c = a.dot(&b).unwrap();
        assert_eq!(c.as_slice(), &vec![vec![58.0, 139.0], vec![64.0, 154.0]]);
    }

    #[test]
    fn test_dot_invalid_dimensions() {
        let b = Matrix::from_vec(vec![vec![1.0, 4.0], vec![2.0, 5.0]]).unwrap();
        let a = Matrix::from_vec(vec![vec![7.0, 9.0, 11.0], vec![8.0, 10.0, 12.0]]).unwrap();
        assert!(a.dot(&b).is_err());
    }

    #[test]
    fn test_transpose() {
        let a = Matrix::from_vec(vec![vec![1.0, 2.0, 3.0], vec![4.0, 5.0, 6.0]]).unwrap();
        let t = a.transpose();
        assert_eq!(
            t.as_slice(),
            &vec![vec![1.0, 4.0], vec![2.0, 5.0], vec![3.0, 6.0]]
        );
    }
}
