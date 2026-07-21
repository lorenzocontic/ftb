mod config;
mod formatter;
mod html_exporter;
mod markdown_exporter;
mod node;
mod report;
mod sample_tree;
mod scanner;
mod tree_builder;

use scanner::Scanner;
use tree_builder::TreeBuilder;

fn main() {

    println!(

        "Scanning project...\n"

    );

    let nodes =

        Scanner::scan();

    report::summary(

        &nodes

    );

    let tree =

        TreeBuilder::build(

            &nodes

        );

    println!(

        "Generated Tree\n"

    );

    println!("{}", tree);

    markdown_exporter::export(

        &tree

    );

    html_exporter::export(

        &tree

    );

    println!();

    println!(

        "Visualization completed."

    );

}
