//! Example demonstrating field reference access with diff_reflect.
//!
//! This example shows how to:
//! - Use diff_reflect to get references to changed fields
//! - Downcast PartialReflect to concrete types
//! - Handle nested structures
//! - Work with collections

use bevy_reflect::Reflect;
use hash_diff::{diff_reflect, ChangeType};
use serde::Serialize;

#[derive(Serialize, Reflect)]
struct Address {
    street: String,
    city: String,
    zip: String,
}

#[derive(Serialize, Reflect)]
struct User {
    id: u64,
    name: String,
    email: String,
    address: Address,
    tags: Vec<String>,
}

fn main() {
    println!("=== diff_reflect Demo ===\n");

    // Example 1: Basic field changes with value access
    println!("--- Basic Field Changes ---");
    let old_user = User {
        id: 1,
        name: "Alice".into(),
        email: "alice@old.com".into(),
        address: Address {
            street: "123 Main St".into(),
            city: "New York".into(),
            zip: "10001".into(),
        },
        tags: vec!["admin".into(), "verified".into()],
    };

    let new_user = User {
        id: 1,
        name: "Alice".into(),
        email: "alice@new.com".into(), // Changed
        address: Address {
            street: "123 Main St".into(),
            city: "Los Angeles".into(), // Changed
            zip: "90001".into(),        // Changed
        },
        tags: vec!["admin".into(), "verified".into(), "premium".into()], // Added
    };

    let changes = diff_reflect(&old_user, &new_user).unwrap();

    println!("Detected {} changes:\n", changes.len());

    for change in &changes {
        match change.change_type {
            ChangeType::Modified => {
                print!("  MODIFIED: {}", change.path);

                // Try to access and display the actual values
                if let (Some(old_val), Some(new_val)) = (&change.old, &change.new) {
                    // Try String
                    if let (Some(old_str), Some(new_str)) = (
                        old_val.try_downcast_ref::<String>(),
                        new_val.try_downcast_ref::<String>(),
                    ) {
                        println!(" \"{}\" -> \"{}\"", old_str, new_str);
                        continue;
                    }
                    // Try u64
                    if let (Some(old_n), Some(new_n)) = (
                        old_val.try_downcast_ref::<u64>(),
                        new_val.try_downcast_ref::<u64>(),
                    ) {
                        println!(" {} -> {}", old_n, new_n);
                        continue;
                    }
                    println!();
                } else {
                    println!();
                }
            }
            ChangeType::Added => {
                print!("  ADDED: {}", change.path);
                if let Some(new_val) = &change.new {
                    if let Some(s) = new_val.try_downcast_ref::<String>() {
                        println!(" \"{}\"", s);
                        continue;
                    }
                }
                println!();
            }
            ChangeType::Removed => {
                print!("  REMOVED: {}", change.path);
                if let Some(old_val) = &change.old {
                    if let Some(s) = old_val.try_downcast_ref::<String>() {
                        println!(" \"{}\"", s);
                        continue;
                    }
                }
                println!();
            }
            ChangeType::VariantChanged => {
                println!("  VARIANT CHANGED: {}", change.path);
            }
            ChangeType::TypeChanged => {
                println!("  TYPE CHANGED: {}", change.path);
            }
        }
    }

    // Example 2: No changes
    println!("\n--- No Changes ---");
    let user_copy = User {
        id: 1,
        name: "Alice".into(),
        email: "alice@old.com".into(),
        address: Address {
            street: "123 Main St".into(),
            city: "New York".into(),
            zip: "10001".into(),
        },
        tags: vec!["admin".into(), "verified".into()],
    };

    let changes = diff_reflect(&old_user, &user_copy).unwrap();
    if changes.is_empty() {
        println!("  No changes detected (as expected)");
    }

    // Example 3: Using reflect paths
    println!("\n--- Reflect Path Format ---");
    let changes = diff_reflect(&old_user, &new_user).unwrap();
    for change in &changes {
        println!(
            "  Display path: {} -> Reflect path: {}",
            change.path,
            change.path.to_reflect_path()
        );
    }
}
