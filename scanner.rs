use crate::node::Node;
use crate::sample_tree;

pub struct Scanner;

impl Scanner {

    pub fn scan() -> Vec<Node> {

        sample_tree::load()

    }

}
