//! Deterministic decision receipts.
use serde::Serialize;
use sha2::{Digest, Sha256};
/// Events emitted by the Receipt aggregate.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ReceiptEvent {
    /// A deterministic receipt was minted.
    Minted {
        /// Deterministic receipt identity.
        receipt: String,
    },
}
/// Outbound Receipt context event port.
pub trait ReceiptPort {
    /// Publish one minted receipt event.
    fn publish(&mut self, event: ReceiptEvent);
}
/// Hash canonical JSON into a short display receipt.
pub fn mint<T: Serialize>(value: &T) -> Result<String, serde_json::Error> {
    let bytes = serde_json::to_vec(value)?;
    let full = format!("{:x}", Sha256::digest(bytes));
    Ok(full[..16].to_owned())
}
/// Mint a deterministic receipt and publish its identity.
pub fn mint_and_emit<T: Serialize, P: ReceiptPort>(
    value: &T,
    port: &mut P,
) -> Result<String, serde_json::Error> {
    let receipt = mint(value)?;
    port.publish(ReceiptEvent::Minted {
        receipt: receipt.clone(),
    });
    Ok(receipt)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn receipts_are_deterministic() {
        assert_eq!(mint(&vec![1, 2]).unwrap(), mint(&vec![1, 2]).unwrap())
    }
    #[test]
    fn mint_emits_the_same_receipt() {
        #[derive(Default)]
        struct Events(Vec<ReceiptEvent>);
        impl ReceiptPort for Events {
            fn publish(&mut self, event: ReceiptEvent) {
                self.0.push(event);
            }
        }
        let mut events = Events::default();
        let receipt = mint_and_emit(&vec![1, 2], &mut events).unwrap();
        assert_eq!(events.0, vec![ReceiptEvent::Minted { receipt }]);
    }
}
