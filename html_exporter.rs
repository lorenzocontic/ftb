use crate::formatter::Formatter;

pub fn export(

    tree: &str

) {

    println!();

    println!("HTML Export\n");

    println!(

        "{}",

        Formatter::html(tree)

    );

}
