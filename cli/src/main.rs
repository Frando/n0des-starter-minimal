use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()> {
    let node = shared::Node::spawn().await?;
    println!("my node_id is: {}", node.node_id());

    Ok(())
}
