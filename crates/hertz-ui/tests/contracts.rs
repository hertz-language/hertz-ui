use hertz_ui::{Constraints, Element, Node};
#[test]
fn keyed_elements_preserve_identity() {
    let e = Element::new("Button", vec![Node::Text("Save".into())]).with_key("save");
    assert_eq!(e.key.as_deref(), Some("save"));
    assert_eq!(e.children.len(), 1);
}
#[test]
fn constraints_reject_invalid_bounds() {
    assert!(
        Constraints {
            min_width: 0.0,
            max_width: 10.0,
            min_height: 0.0,
            max_height: 20.0
        }
        .is_valid()
    );
    assert!(
        !Constraints {
            min_width: 10.0,
            max_width: 1.0,
            min_height: 0.0,
            max_height: 20.0
        }
        .is_valid()
    );
}
