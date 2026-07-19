use stl23mf::diagnostics::{analyze_mesh, DefectInventory};
use stl23mf::models::mesh::Mesh;

#[test]
fn test_diagnostics_contract() {
    let mesh = Mesh::new();
    let analysis = analyze_mesh(&mesh);
    assert_eq!(analysis.vertex_count, 0);
    assert_eq!(analysis.triangle_count, 0);
    assert!(analysis.defects.is_defect_free());
    assert_eq!(analysis.defects.total_defects(), 0);
    assert_eq!(analysis.defects, DefectInventory::new_zero());
}
