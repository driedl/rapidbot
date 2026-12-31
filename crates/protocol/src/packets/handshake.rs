use rapidbot_buf::{BoundedString, Decode, Encode};

use super::packet;

/// `ClientIntentionPacket`.
#[derive(Debug, Clone, PartialEq, Eq, Encode, Decode)]
pub struct Intention {
    #[var]
    pub protocol_version: i32,
    /// The client sends the host it connected to *after* SRV resolution.
    pub host: BoundedString<255>,
    pub port: u16,
    pub intent: Intent,
}
packet!(Intention, handshake, serverbound, INTENTION);

/// `ClientIntent`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Encode, Decode)]
pub enum Intent {
    Status = 1,
    Login = 2,
    Transfer = 3,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Packet;
    use rapidbot_buf::DecodeError;

    #[test]
    fn intention_roundtrips() {
        let packet = Intention {
            protocol_version: 777,
            host: "localhost".into(),
            port: 25565,
            intent: Intent::Login,
        };
        let bytes = rapidbot_buf::to_bytes(&packet);
        assert_eq!(Intention::decode(&mut bytes.as_slice()), Ok(packet.clone()));
        assert_eq!(Intention::from_body(&bytes), Ok(packet));
    }

    #[test]
    fn intention_rejects_truncated_and_bad_intent() {
        let packet = Intention {
            protocol_version: 777,
            host: "example.com".into(),
            port: 25565,
            intent: Intent::Status,
        };
        let bytes = rapidbot_buf::to_bytes(&packet);
        for n in [0, 1, bytes.len() - 1] {
            assert!(
                Intention::decode(&mut bytes[..n].as_ref()).is_err(),
                "expected error at {n}"
            );
        }
        // Intent discriminants start at 1; 0 and 4 are invalid.
        let mut bad = bytes.clone();
        *bad.last_mut().unwrap() = 0;
        assert!(matches!(
            Intention::decode(&mut bad.as_slice()),
            Err(DecodeError::InvalidDiscriminant { ty: "Intent", .. })
        ));
        *bad.last_mut().unwrap() = 4;
        assert!(matches!(
            Intention::decode(&mut bad.as_slice()),
            Err(DecodeError::InvalidDiscriminant { ty: "Intent", .. })
        ));
    }
}
