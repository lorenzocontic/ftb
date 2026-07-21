use crate::node::Node;

pub struct TreeBuilder;

impl TreeBuilder {

    pub fn build(

        nodes: &[Node]

    ) -> String {

        let mut tree =

            String::from("project/\n\n");

        for node in nodes {

            if node.is_folder {

                tree.push_str(

                    &format!(

                        "├── {}/\n\n",

                        node.name

                    )

                );

            } else {

                tree.push_str(

                    &format!(

                        "├── {}\n\n",

                        node.name

                    )

                );

            }

        }

        tree

    }

}
