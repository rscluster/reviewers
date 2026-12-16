use reviewers::formats::md::{heading_slugs, slugify};

fn main() {
    for title in ["Hello, World!", "Installation & Setup", "snake_case"] {
        println!("{title:?} -> {}", slugify(title));
    }

    let markdown = "# Overview\n\n## Usage\n\n## Usage\n";
    let mut slugs: Vec<String> = heading_slugs(markdown).into_iter().collect();
    slugs.sort();
    println!("{slugs:?}");
}
