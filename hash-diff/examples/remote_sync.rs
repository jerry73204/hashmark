//! Example: Syncing data between peers using Merkle trees.
//!
//! This example demonstrates a common distributed systems pattern:
//! 1. Peer A sends its Merkle tree (not the actual data) to Peer B
//! 2. Peer B compares against local data to find differences
//! 3. Peer B can access local field values for the changed paths
//!
//! This is efficient because:
//! - Only the hash tree is transmitted, not the full data
//! - Comparison is O(log n) when subtrees match
//! - Field references allow processing only what changed

use bevy_reflect::Reflect;
use hash_diff::{tree_hash, ChangeType, Merkle};
use serde::{Deserialize, Serialize};

/// Configuration that needs to be synchronized between peers.
#[derive(Debug, Clone, Serialize, Deserialize, Reflect)]
struct Config {
    server_name: String,
    port: u16,
    max_connections: u32,
    features: Features,
}

#[derive(Debug, Clone, Serialize, Deserialize, Reflect)]
struct Features {
    logging: bool,
    metrics: bool,
    tracing: bool,
}

/// Peer A: The source of truth.
/// Computes and sends its Merkle tree to other peers.
fn peer_a_send_merkle() -> String {
    println!("=== Peer A ===\n");

    let config = Config {
        server_name: "production-server".into(),
        port: 8080,
        max_connections: 1000,
        features: Features {
            logging: true,
            metrics: true,
            tracing: false,
        },
    };

    println!("Peer A config: {:?}\n", config);

    // Compute Merkle tree
    let merkle = tree_hash(&config).unwrap();
    println!("Computed Merkle tree (root digest: {})\n", merkle.digest);

    // Serialize for transmission (user chooses format)
    let json = serde_json::to_string(&merkle).unwrap();
    println!("Serialized to JSON ({} bytes)\n", json.len());

    json
}

/// Peer B: Has potentially outdated data.
/// Receives Merkle tree and compares against local data.
fn peer_b_receive_and_compare(received_json: &str) {
    println!("=== Peer B ===\n");

    // Local config (potentially outdated)
    let local_config = Config {
        server_name: "production-server".into(),
        port: 9000,           // Different!
        max_connections: 500, // Different!
        features: Features {
            logging: true,
            metrics: false, // Different!
            tracing: false,
        },
    };

    println!("Peer B local config: {:?}\n", local_config);

    // Deserialize received Merkle tree
    let remote_merkle: Merkle = serde_json::from_str(received_json).unwrap();
    println!(
        "Received Merkle tree (root digest: {})\n",
        remote_merkle.digest
    );

    // Quick check: compare root digests
    let local_merkle = tree_hash(&local_config).unwrap();
    if remote_merkle.digest == local_merkle.digest {
        println!("Configs are in sync!");
        return;
    }

    println!("Root digests differ - finding specific changes...\n");

    // Get detailed changes with references to local values
    let changes = remote_merkle.diff_with_data_reflect(&local_config).unwrap();

    println!("Found {} differences:\n", changes.len());

    for change in &changes {
        let change_str = match change.change_type {
            ChangeType::Modified => "MODIFIED",
            ChangeType::Added => "ADDED (in remote)",
            ChangeType::Removed => "REMOVED (in remote)",
            ChangeType::VariantChanged => "VARIANT CHANGED",
            ChangeType::TypeChanged => "TYPE CHANGED",
        };

        print!("  {:12} {}", change_str, change.path);

        // Access the local value via reflection
        if let Some(local_val) = &change.local {
            if let Some(v) = local_val.try_downcast_ref::<u16>() {
                print!(" = {}", v);
            } else if let Some(v) = local_val.try_downcast_ref::<u32>() {
                print!(" = {}", v);
            } else if let Some(v) = local_val.try_downcast_ref::<bool>() {
                print!(" = {}", v);
            } else if let Some(v) = local_val.try_downcast_ref::<String>() {
                print!(" = \"{}\"", v);
            }
        }
        println!();
    }

    // Verification
    println!();
    let matches = remote_merkle.verify(&local_config).unwrap();
    println!(
        "Local config matches remote Merkle? {}",
        if matches { "Yes" } else { "No" }
    );
}

fn main() {
    println!("=== Remote Merkle Tree Sync Demo ===\n");

    // Peer A sends its Merkle tree
    let transmitted_json = peer_a_send_merkle();

    println!("--- Network Transfer ---\n");
    println!(
        "Transmitted {} bytes (Merkle tree only, not the actual data)\n",
        transmitted_json.len()
    );

    // Peer B receives and compares
    peer_b_receive_and_compare(&transmitted_json);

    println!("\n--- Workflow Summary ---\n");
    println!("1. Peer A computes Merkle tree from config");
    println!("2. Peer A sends Merkle tree to Peer B (small payload)");
    println!("3. Peer B compares received tree with local config");
    println!("4. Peer B identifies exactly which fields differ");
    println!("5. Peer B can request only the changed data from Peer A");
}
