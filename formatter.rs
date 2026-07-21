pub struct Formatter;

impl Formatter {

    pub fn markdown(

        tree: &str

    ) -> String {

        format!(

            "```text\n{}\n```",

            tree

        )

    }

    pub fn html(

        tree: &str

    ) -> String {

        format!(

            "<pre>{}</pre>",

            tree

        )

    }

}
