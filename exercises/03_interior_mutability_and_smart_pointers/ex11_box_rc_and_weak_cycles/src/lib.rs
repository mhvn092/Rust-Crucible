//! Exercise 11: `Box<T>` Recursive AST, `Rc<T>` Shared Ownership & Breaking Cycles with `Weak<T>`

use std::cell::RefCell;
use std::rc::{Rc, Weak};

#[derive(Debug)]
pub enum Expr {
    Num(i64),
    Add(Box<Expr>, Box<Expr>),
    Mul(Box<Expr>, Box<Expr>),
}

/// Recursively evaluate an `Expr` AST.
pub fn eval(expr: &Expr) -> i64 {
    // TODO: match Num, Add, Mul recursively
    let _ = expr;
    todo!()
}

/// Tree node where `parent` MUST use `Weak` to prevent `Rc` reference cycles & leaks!
pub struct TreeNode {
    pub value: i32,
    pub parent: RefCell<Weak<TreeNode>>,
    pub children: RefCell<Vec<Rc<TreeNode>>>,
}

impl TreeNode {
    pub fn new(value: i32) -> Rc<Self> {
        // TODO: construct Rc<TreeNode>
        let _ = value;
        todo!()
    }

    /// Attach `child` to `parent`, setting `child.parent` to `Rc::downgrade(parent)`.
    pub fn add_child(parent: &Rc<Self>, child: Rc<Self>) {
        // TODO: set child's weak parent link and push child into parent.children
        let _ = (parent, child);
        todo!()
    }

    /// Return the parent's `value` if the parent `Rc` is still alive (`Weak::upgrade`).
    pub fn parent_value(&self) -> Option<i32> {
        // TODO: upgrade parent Weak and read its value
        todo!()
    }
}
