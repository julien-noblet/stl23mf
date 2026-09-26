use crate::mesh::Mesh;

/// Removes triangles that have collapsed vertex indices (fewer than 3 distinct vertices).
/// Returns the number of degenerate faces removed.
pub fn remove_degenerate_faces(mesh: &mut Mesh) -> usize {
    let initial_count = mesh.triangles.len();

    mesh.triangles.retain(|t| {
        // Collapsed vertex indices (topologically invalid elements with < 3 distinct vertices)
        t.v1 != t.v2 && t.v2 != t.v3 && t.v3 != t.v1
    });

    initial_count - mesh.triangles.len()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mesh::Triangle;

    #[test]
    fn test_remove_collapsed_triangles() {
        let mut mesh = Mesh::new();
        let v0 = mesh.add_vertex(0.0, 0.0, 0.0);
        let v1 = mesh.add_vertex(1.0, 0.0, 0.0);
        let v2 = mesh.add_vertex(0.0, 1.0, 0.0);

        // Valid triangle
        mesh.add_triangle(v0, v1, v2);
        // Collapsed indices triangle
        mesh.add_triangle(v0, v1, v0);

        assert_eq!(mesh.triangle_count(), 2);
        let removed = remove_degenerate_faces(&mut mesh);
        assert_eq!(removed, 1);
        assert_eq!(mesh.triangle_count(), 1);
        assert_eq!(mesh.triangles[0], Triangle::new(v0, v1, v2));
    }

    #[test]
    fn test_preserve_non_collapsed_triangles() {
        let mut mesh = Mesh::new();
        let v0 = mesh.add_vertex(0.0, 0.0, 0.0);
        let v1 = mesh.add_vertex(1.0, 0.0, 0.0);
        let v2 = mesh.add_vertex(2.0, 0.0, 0.0); // Collinear with v0 and v1, but 3 distinct vertices

        mesh.add_triangle(v0, v1, v2);
        assert_eq!(mesh.triangle_count(), 1);

        let removed = remove_degenerate_faces(&mut mesh);
        assert_eq!(removed, 0);
        assert_eq!(mesh.triangle_count(), 1);
    }
}
