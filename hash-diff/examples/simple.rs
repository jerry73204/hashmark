use hash_diff::{merkle_diff, tree_hash, ChangeType, Diff};
use serde::Serialize;

#[derive(Serialize)]
struct Address {
    street: String,
    city: String,
    zip: String,
}

#[derive(Serialize)]
struct User {
    id: u64,
    name: String,
    email: String,
    address: Address,
    tags: Vec<String>,
}

#[derive(Serialize)]
#[allow(dead_code)]
enum Status {
    Active,
    Suspended { reason: String },
    Deleted,
}

fn main() {
    println!("=== Serde-based Tree Hash Demo ===\n");

    // Example 1: Struct with nested fields
    println!("--- Nested Struct Diff ---");
    let user1 = User {
        id: 1,
        name: "Alice".into(),
        email: "alice@example.com".into(),
        address: Address {
            street: "123 Main St".into(),
            city: "New York".into(),
            zip: "10001".into(),
        },
        tags: vec!["admin".into(), "verified".into()],
    };

    let user2 = User {
        id: 1,
        name: "Alice".into(),
        email: "alice@newdomain.com".into(), // Changed
        address: Address {
            street: "123 Main St".into(),
            city: "Los Angeles".into(), // Changed
            zip: "90001".into(),        // Changed
        },
        tags: vec!["admin".into(), "verified".into(), "premium".into()], // Added
    };

    let m1 = tree_hash(&user1).unwrap();
    let m2 = tree_hash(&user2).unwrap();

    println!("User1 digest: {}", m1.digest);
    println!("User2 digest: {}", m2.digest);

    match merkle_diff(&m1, &m2) {
        Diff::Same => println!("No changes"),
        Diff::Different(detail) => {
            println!("Changes detected:");
            for (path, change_type) in detail.changed_paths() {
                let change_str = match change_type {
                    ChangeType::Modified => "Modified",
                    ChangeType::Added => "Added",
                    ChangeType::Removed => "Removed",
                    ChangeType::VariantChanged => "Variant changed",
                    ChangeType::TypeChanged => "Type changed",
                };
                println!("  {} - {}", path, change_str);
            }
        }
    }

    // Example 2: Enum variant changes
    println!("\n--- Enum Diff ---");
    let status1 = Status::Active;
    let status2 = Status::Suspended {
        reason: "Policy violation".into(),
    };

    let s1 = tree_hash(&status1).unwrap();
    let s2 = tree_hash(&status2).unwrap();

    match merkle_diff(&s1, &s2) {
        Diff::Same => println!("No changes"),
        Diff::Different(detail) => {
            println!("Changes detected:");
            for (path, change_type) in detail.changed_paths() {
                println!("  {} - {:?}", path, change_type);
            }
        }
    }

    // Example 3: Identical data
    println!("\n--- Identical Data ---");
    let bob1 = User {
        id: 42,
        name: "Bob".into(),
        email: "bob@example.com".into(),
        address: Address {
            street: "456 Oak Ave".into(),
            city: "Boston".into(),
            zip: "02101".into(),
        },
        tags: vec!["user".into()],
    };

    let bob2 = User {
        id: 42,
        name: "Bob".into(),
        email: "bob@example.com".into(),
        address: Address {
            street: "456 Oak Ave".into(),
            city: "Boston".into(),
            zip: "02101".into(),
        },
        tags: vec!["user".into()],
    };

    let x1 = tree_hash(&bob1).unwrap();
    let x2 = tree_hash(&bob2).unwrap();

    println!("Bob1 digest: {}", x1.digest);
    println!("Bob2 digest: {}", x2.digest);
    println!(
        "Are they the same? {}",
        if merkle_diff(&x1, &x2) == Diff::Same {
            "Yes!"
        } else {
            "No"
        }
    );
}
