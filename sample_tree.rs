use crate::node::Node;

pub fn load() -> Vec<Node> {

    vec![

        Node {

            name: "src".into(),

            is_folder: true,

        },

        Node {

            name: "main.rs".into(),

            is_folder: false,

        },

        Node {

            name: "scanner.rs".into(),

            is_folder: false,

        },

        Node {

            name: "report.rs".into(),

            is_folder: false,

        },

        Node {

            name: "Cargo.toml".into(),

            is_folder: false,

        },

        Node {

            name: "README.md".into(),

            is_folder: false,

        }

    ]

}
