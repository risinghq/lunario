pub type Vector = [f64; 3];

pub fn add(a: Vector, b: Vector) -> Vector {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub fn subtract(a: Vector, b: Vector) -> Vector {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub fn scale(a: Vector, factor: f64) -> Vector {
    a.map(|x| x * factor)
}

pub fn dot(a: Vector, b: Vector) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn cross(a: Vector, b: Vector) -> Vector {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub fn length(a: Vector) -> f64 {
    dot(a, a).sqrt()
}

pub fn unit(a: Vector) -> Vector {
    scale(a, 1.0 / length(a))
}

/// Angle between two unit vectors, which the chord gives better than the dot
/// product when it is small.
pub fn angle_between(a: Vector, b: Vector) -> f64 {
    2.0 * (length(subtract(a, b)) / 2.0).min(1.0).asin()
}

/// Turns a vector around the third axis, from the first axis to the second.
pub fn turn(a: Vector, angle: f64) -> Vector {
    let (sine, cosine) = angle.sin_cos();

    [
        a[0] * cosine - a[1] * sine,
        a[0] * sine + a[1] * cosine,
        a[2],
    ]
}

pub fn rotate(matrix: [Vector; 3], a: Vector) -> Vector {
    matrix.map(|row| dot(row, a))
}
