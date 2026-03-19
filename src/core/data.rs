//! Core data structures

pub struct Point2D {
    pub x: f64,
    pub y: f64,
}

pub struct Point3D {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

pub struct Series {
    pub name: String,
    pub points: Vec<Point2D>,
}

pub struct Chart {
    pub title: String,
    pub series: Vec<Series>,
}

pub struct Canvas {
    pub width: u32,
    pub height: u32,
}
