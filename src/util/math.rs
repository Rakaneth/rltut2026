use sola_raylib::math::Vector2;

pub fn lerp(v0: f32, v1: f32, t: f32) -> f32 {
    (1.0 - t) * v0 + t * v1
}

pub fn lerp_vector(v0: Vector2, v1: Vector2, t: f32) -> Vector2 {
    let mut result = Vector2::zero();
    result.x = lerp(v0.x, v1.x, t);
    result.y = lerp(v0.y, v1.y, t);
    result
}
