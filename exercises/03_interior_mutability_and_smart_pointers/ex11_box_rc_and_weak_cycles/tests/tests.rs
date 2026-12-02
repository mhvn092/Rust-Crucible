use ex11_box_rc_and_weak_cycles::*;
use std::rc::Rc;

#[test]
fn test_box_ast_and_weak_parent_no_cycle() {
    let ast = Expr::Mul(
        Box::new(Expr::Add(Box::new(Expr::Num(2)), Box::new(Expr::Num(3)))),
        Box::new(Expr::Num(4)),
    );
    assert_eq!(eval(&ast), 20);

    let root = TreeNode::new(1);
    let leaf = TreeNode::new(2);
    let leaf_weak = Rc::downgrade(&leaf);
    TreeNode::add_child(&root, leaf);
    assert_eq!(root.children.borrow()[0].parent_value(), Some(1));

    // Drop root -> leaf should also drop because there is NO strong cycle!
    drop(root);
    assert!(leaf_weak.upgrade().is_none(), "reference cycle leaked TreeNode!");
}
