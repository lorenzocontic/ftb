use crate::node::Node;

pub fn summary(

    nodes: &[Node]

) {

    let folders =

        nodes.iter()

            .filter(|n| n.is_folder)

            .count();

    let files =

        nodes.len() - folders;

    println!(

        "Folders: {}",

        folders

    );

    println!(

        "Files: {}",

        files

    );

    println!();

}
