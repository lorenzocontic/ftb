use crate::formatter::Formatter;

pub fn export(

    tree: &str

) {

    println!();

    println!("Markdown Export\n");

    println!(

        "{}",

        Formatter::markdown(tree)

    );

}
