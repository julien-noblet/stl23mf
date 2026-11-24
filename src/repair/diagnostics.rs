use crate::mesh::Mesh;
use std::collections::{HashMap, VecDeque};

/// Detailed topological health metrics of a mesh.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeshHealth {
    /// True if every edge is shared by exactly 2 faces, forming a closed watertight 2-manifold.
    pub is_watertight: bool,
    /// Number of open boundary edges (degree 1).
    pub open_edges: usize,
    /// Number of non-manifold edges (degree >= 3).
    pub non_manifold_edges: usize,
    /// Number of manifold edges (degree 2).
    pub manifold_edges: usize,
    /// Total unique undirected edges.
    pub total_edges: usize,
    /// Number of disconnected connected components / shells.
    pub component_count: usize,
}

impl MeshHealth {
    /// Analyzes the topological health and manifoldness of a mesh.
    pub fn analyze(mesh: &Mesh) -> Self {
        let num_triangles = mesh.triangle_count();
        if num_triangles == 0 {
            return Self {
                is_watertight: false,
                open_edges: 0,
                non_manifold_edges: 0,
                manifold_edges: 0,
                total_edges: 0,
                component_count: 0,
            };
        }

        // Map undirected edges to incident triangles
        let mut edge_to_tris: HashMap<(u32, u32), Vec<usize>> = HashMap::new();
        for (t_idx, tri) in mesh.triangles.iter().enumerate() {
            let u_edges = [
                (tri.v1.min(tri.v2), tri.v1.max(tri.v2)),
                (tri.v2.min(tri.v3), tri.v2.max(tri.v3)),
                (tri.v3.min(tri.v1), tri.v3.max(tri.v1)),
            ];
            for e in u_edges {
                edge_to_tris.entry(e).or_default().push(t_idx);
            }
        }

        let total_edges = edge_to_tris.len();
        let mut open_edges = 0;
        let mut manifold_edges = 0;
        let mut non_manifold_edges = 0;

        for tris in edge_to_tris.values() {
            match tris.len() {
                1 => open_edges += 1,
                2 => manifold_edges += 1,
                _ => non_manifold_edges += 1,
            }
        }

        // Build face adjacency graph to count connected components
        let mut adj: Vec<Vec<usize>> = vec![Vec::new(); num_triangles];
        for tris in edge_to_tris.values() {
            if tris.len() >= 2 {
                for &t1 in tris {
                    for &t2 in tris {
                        if t1 != t2 {
                            adj[t1].push(t2);
                        }
                    }
                }
            }
        }

        let mut visited = vec![false; num_triangles];
        let mut component_count = 0;

        for i in 0..num_triangles {
            if visited[i] {
                continue;
            }
            component_count += 1;
            let mut queue = VecDeque::new();
            visited[i] = true;
            queue.push_back(i);

            while let Some(curr) = queue.pop_front() {
                for &nbr in &adj[curr] {
                    if !visited[nbr] {
                        visited[nbr] = true;
                        queue.push_back(nbr);
                    }
                }
            }
        }

        let is_watertight = open_edges == 0 && non_manifold_edges == 0 && num_triangles > 0;

        Self {
            is_watertight,
            open_edges,
            non_manifold_edges,
            manifold_edges,
            total_edges,
            component_count,
        }
    }

    /// Single line summary status.
    pub fn summary_line(&self) -> String {
        if self.is_watertight {
            format!(
                "Status: Manifold (watertight solid, {} shells, 0 defects)",
                self.component_count
            )
        } else {
            let mut defects = Vec::new();
            if self.open_edges > 0 {
                defects.push(format!("{} open boundary edge(s)", self.open_edges));
            }
            if self.non_manifold_edges > 0 {
                defects.push(format!("{} non-manifold edge(s)", self.non_manifold_edges));
            }
            if defects.is_empty() {
                defects.push("empty or unclosed geometry".to_string());
            }
            format!(
                "Status: Non-manifold ({}, {} shell(s))",
                defects.join(", "),
                self.component_count
            )
        }
    }

    /// Short defect description suitable for prompting escalation.
    pub fn defect_description(&self) -> String {
        let mut defects = Vec::new();
        if self.open_edges > 0 {
            defects.push(format!("{} open edge(s)", self.open_edges));
        }
        if self.non_manifold_edges > 0 {
            defects.push(format!("{} non-manifold edge(s)", self.non_manifold_edges));
        }
        if defects.is_empty() {
            "0 triangles".to_string()
        } else {
            defects.join(", ")
        }
    }

    /// Detailed multiline diagnostic block for verbose output.
    pub fn detailed_block(&self, mesh: &Mesh) -> String {
        let mut lines = Vec::new();
        lines.push("=== Final Mesh Topological Diagnostic ===".to_string());
        lines.push(format!(
            "Topology        : {}",
            if self.is_watertight {
                "Watertight 2-Manifold"
            } else {
                "Non-manifold"
            }
        ));
        lines.push(format!("Shells / Bodies : {}", self.component_count));
        lines.push(format!("Vertices        : {}", mesh.vertex_count()));
        lines.push(format!("Triangles       : {}", mesh.triangle_count()));
        lines.push(format!("Total Edges     : {}", self.total_edges));
        if self.total_edges > 0 {
            let manifold_pct = (self.manifold_edges as f64 / self.total_edges as f64) * 100.0;
            lines.push(format!(
                "  - Manifold (degree 2)      : {} ({:.1}%)",
                self.manifold_edges, manifold_pct
            ));
            lines.push(format!(
                "  - Open boundary (degree 1) : {}",
                self.open_edges
            ));
            lines.push(format!(
                "  - Non-manifold (degree >=3): {}",
                self.non_manifold_edges
            ));
        }
        if let Some((min, max)) = mesh.bounding_box() {
            let dx = max[0] - min[0];
            let dy = max[1] - min[1];
            let dz = max[2] - min[2];
            lines.push(format!(
                "Bounding Box    : [{:.2} x {:.2} x {:.2}]",
                dx, dy, dz
            ));
        }
        lines.push("==========================================".to_string());
        lines.join("\n")
    }

    /// Returns the penalty score for evaluating topological defects.
    /// Watertight manifold mesh with positive edges has score 0.
    /// An empty mesh or degenerate mesh with 0 total edges has usize::MAX.
    /// Otherwise, penalty = (non_manifold_edges * 2) + open_edges.
    pub fn penalty_score(&self) -> usize {
        if self.total_edges == 0 {
            usize::MAX
        } else if self.is_watertight {
            0
        } else {
            (self.non_manifold_edges * 2) + self.open_edges
        }
    }

    /// Evaluates if `self` is strictly better than `other`.
    ///
    /// - Any candidate with 0 total edges (empty/degenerate) is strictly disqualified.
    /// - Watertight manifold is strictly better than non-watertight.
    /// - For non-watertight, lower penalty score is strictly better.
    /// - If penalty scores are equal, lower tier rank is strictly better (tie-breaker preferring less geometric mutation).
    pub fn is_strictly_better(&self, other: &Self, self_tier: u8, other_tier: u8) -> bool {
        // Disqualify empty mesh candidates completely
        if self.total_edges == 0 {
            return false;
        }
        if other.total_edges == 0 {
            return true;
        }

        if self.is_watertight && !other.is_watertight {
            return true;
        }
        if !self.is_watertight && other.is_watertight {
            return false;
        }

        let s_score = self.penalty_score();
        let o_score = other.penalty_score();

        if s_score < o_score {
            true
        } else if s_score > o_score {
            false
        } else {
            self_tier < other_tier
        }
    }

    /// Returns a human-friendly string representation of the penalty score.
    /// Returns "disqualified" if the mesh has 0 total edges (empty / degenerate),
    /// or the numeric penalty score as a string otherwise.
    pub fn format_penalty(&self) -> String {
        Self::format_penalty_score(self.penalty_score())
    }

    /// Formats a raw penalty score, rendering `usize::MAX` as "disqualified".
    pub fn format_penalty_score(score: usize) -> String {
        if score == usize::MAX {
            "disqualified".to_string()
        } else {
            score.to_string()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_penalty_score_and_comparison() {
        let watertight = MeshHealth {
            is_watertight: true,
            open_edges: 0,
            non_manifold_edges: 0,
            manifold_edges: 18,
            total_edges: 18,
            component_count: 1,
        };
        assert_eq!(watertight.penalty_score(), 0);

        let non_watertight_a = MeshHealth {
            is_watertight: false,
            open_edges: 4,
            non_manifold_edges: 1,
            manifold_edges: 10,
            total_edges: 15,
            component_count: 1,
        };
        // 1 * 2 + 4 = 6
        assert_eq!(non_watertight_a.penalty_score(), 6);

        let non_watertight_b = MeshHealth {
            is_watertight: false,
            open_edges: 2,
            non_manifold_edges: 0,
            manifold_edges: 10,
            total_edges: 12,
            component_count: 1,
        };
        // 0 * 2 + 2 = 2
        assert_eq!(non_watertight_b.penalty_score(), 2);

        // Watertight is strictly better than non-watertight even with higher tier rank
        assert!(watertight.is_strictly_better(&non_watertight_b, 5, 1));
        assert!(!non_watertight_b.is_strictly_better(&watertight, 1, 5));

        // non_watertight_b has lower penalty score than non_watertight_a
        assert!(non_watertight_b.is_strictly_better(&non_watertight_a, 2, 1));
        assert!(!non_watertight_a.is_strictly_better(&non_watertight_b, 1, 2));

        // Equal penalty score tie-breaker prefers lower tier rank
        let non_watertight_c = MeshHealth {
            is_watertight: false,
            open_edges: 2,
            non_manifold_edges: 0,
            manifold_edges: 10,
            total_edges: 12,
            component_count: 1,
        };
        // rank 1 (e.g. Light) vs rank 2 (e.g. Medium)
        assert!(non_watertight_b.is_strictly_better(&non_watertight_c, 1, 2));
        assert!(!non_watertight_c.is_strictly_better(&non_watertight_b, 2, 1));

        // Empty mesh (total_edges == 0) is strictly disqualified
        let empty = MeshHealth {
            is_watertight: false,
            open_edges: 0,
            non_manifold_edges: 0,
            manifold_edges: 0,
            total_edges: 0,
            component_count: 0,
        };
        assert_eq!(empty.penalty_score(), usize::MAX);
        assert_eq!(empty.format_penalty(), "disqualified");
        assert_eq!(non_watertight_a.format_penalty(), "6");
        assert_eq!(watertight.format_penalty(), "0");

        // Valid non-watertight beats empty mesh even if empty mesh has lower tier rank
        assert!(non_watertight_a.is_strictly_better(&empty, 5, 1));
        assert!(!empty.is_strictly_better(&non_watertight_a, 1, 5));
        // Empty mesh cannot beat another empty mesh
        assert!(!empty.is_strictly_better(&empty, 1, 2));
    }

    #[test]
    fn test_empty_mesh_health() {
        let mesh = Mesh::new();
        let health = MeshHealth::analyze(&mesh);
        assert!(!health.is_watertight);
        assert_eq!(health.total_edges, 0);
        assert_eq!(health.component_count, 0);
    }

    #[test]
    fn test_watertight_cube_health() {
        let mut mesh = Mesh::new();
        let v000 = mesh.add_vertex(0.0, 0.0, 0.0);
        let v100 = mesh.add_vertex(10.0, 0.0, 0.0);
        let v110 = mesh.add_vertex(10.0, 10.0, 0.0);
        let v010 = mesh.add_vertex(0.0, 10.0, 0.0);
        let v001 = mesh.add_vertex(0.0, 0.0, 10.0);
        let v101 = mesh.add_vertex(10.0, 0.0, 10.0);
        let v111 = mesh.add_vertex(10.0, 10.0, 10.0);
        let v011 = mesh.add_vertex(0.0, 10.0, 10.0);

        mesh.add_triangle(v000, v100, v110);
        mesh.add_triangle(v000, v110, v010);
        mesh.add_triangle(v001, v111, v101);
        mesh.add_triangle(v001, v011, v111);
        mesh.add_triangle(v000, v101, v100);
        mesh.add_triangle(v000, v001, v101);
        mesh.add_triangle(v010, v110, v111);
        mesh.add_triangle(v010, v111, v011);
        mesh.add_triangle(v000, v010, v011);
        mesh.add_triangle(v000, v011, v001);
        mesh.add_triangle(v100, v101, v111);
        mesh.add_triangle(v100, v111, v110);

        let health = MeshHealth::analyze(&mesh);
        assert!(health.is_watertight);
        assert_eq!(health.open_edges, 0);
        assert_eq!(health.non_manifold_edges, 0);
        assert_eq!(health.manifold_edges, 18);
        assert_eq!(health.total_edges, 18);
        assert_eq!(health.component_count, 1);
        assert!(health.summary_line().contains("Manifold"));
    }

    #[test]
    fn test_open_and_non_manifold_mesh() {
        let mut mesh = Mesh::new();
        let v0 = mesh.add_vertex(0.0, 0.0, 0.0);
        let v1 = mesh.add_vertex(10.0, 0.0, 0.0);
        let v2 = mesh.add_vertex(0.0, 10.0, 0.0);
        let v3 = mesh.add_vertex(0.0, -10.0, 0.0);
        let v4 = mesh.add_vertex(5.0, 5.0, 10.0);

        // 3 triangles sharing edge (v0, v1) -> degree 3 non-manifold edge!
        mesh.add_triangle(v0, v1, v2);
        mesh.add_triangle(v0, v1, v3);
        mesh.add_triangle(v0, v1, v4);

        let health = MeshHealth::analyze(&mesh);
        assert!(!health.is_watertight);
        assert_eq!(health.non_manifold_edges, 1);
        // remaining boundary edges: 2 per triangle = 6 open edges
        assert_eq!(health.open_edges, 6);
        assert!(health.summary_line().contains("Non-manifold"));
        assert!(health.defect_description().contains("6 open edge(s)"));
        assert!(
            health
                .defect_description()
                .contains("1 non-manifold edge(s)")
        );
    }

    #[test]
    fn test_diagnostics_detailed_block_multi_components_and_formatting() {
        use crate::test_helpers::make_cube;

        // Empty mesh summary and defect description
        let empty = Mesh::new();
        let empty_h = MeshHealth::analyze(&empty);
        assert!(
            empty_h
                .summary_line()
                .contains("empty or unclosed geometry")
        );
        assert_eq!(empty_h.defect_description(), "0 triangles");
        let empty_block = empty_h.detailed_block(&empty);
        assert!(empty_block.contains("Non-manifold"));
        assert!(!empty_block.contains("Bounding Box"));

        // Two disconnected watertight cubes -> 2 shells
        let mut multi = make_cube([0.0, 0.0, 0.0], 2.0);
        let cube2 = make_cube([10.0, 0.0, 0.0], 2.0);
        let offset = multi.vertex_count() as u32;
        multi.vertices.extend(cube2.vertices);
        for t in cube2.triangles {
            multi.add_triangle(t.v1 + offset, t.v2 + offset, t.v3 + offset);
        }

        let h_multi = MeshHealth::analyze(&multi);
        assert!(h_multi.is_watertight);
        assert_eq!(h_multi.component_count, 2);
        let block = h_multi.detailed_block(&multi);
        assert!(block.contains("Watertight 2-Manifold"));
        assert!(block.contains("Shells / Bodies : 2"));
        assert!(block.contains("Manifold (degree 2)      : 36 (100.0%)"));
        assert!(block.contains("Bounding Box    : [12.00 x 2.00 x 2.00]"));

        assert_eq!(MeshHealth::format_penalty_score(usize::MAX), "disqualified");
        assert_eq!(MeshHealth::format_penalty_score(0), "0");
        assert_eq!(MeshHealth::format_penalty_score(7), "7");
    }
}
