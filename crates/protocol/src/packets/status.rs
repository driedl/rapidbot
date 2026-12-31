use rapidbot_buf::{Decode, Encode};

use super::packet;

pub mod clientbound {
    use super::*;

    /// `ClientboundStatusResponsePacket`: the server list JSON.
    #[derive(Debug, Clone, PartialEq, Eq, Encode, Decode)]
    pub struct StatusResponse {
        pub json: String,
    }
    packet!(StatusResponse, status, clientbound, STATUS_RESPONSE);

    /// `ClientboundPongResponsePacket`.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Encode, Decode)]
    pub struct PongResponse {
        pub time: i64,
    }
    packet!(PongResponse, status, clientbound, PONG_RESPONSE);
}

pub mod serverbound {
    use super::*;

    /// `ServerboundStatusRequestPacket`: no body.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Encode, Decode)]
    pub struct StatusRequest;
    packet!(StatusRequest, status, serverbound, STATUS_REQUEST);

    /// `ServerboundPingRequestPacket`. Vanilla sends `Util.getMillis()`,
    /// which is `System.nanoTime() / 1e6`: a monotonic clock, not epoch time.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Encode, Decode)]
    pub struct PingRequest {
        pub time: i64,
    }
    packet!(PingRequest, status, serverbound, PING_REQUEST);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Packet;
    use rapidbot_buf::DecodeError;

    #[test]
    fn status_request_is_empty_and_rejects_trailing_bytes() {
        assert_eq!(rapidbot_buf::to_bytes(&serverbound::StatusRequest), []);
        assert_eq!(
            serverbound::StatusRequest::from_body(&[]),
            Ok(serverbound::StatusRequest)
        );
        assert!(matches!(
            serverbound::StatusRequest::from_body(&[0x00]),
            Err(DecodeError::Custom(_))
        ));
    }

    #[test]
    fn ping_pong_roundtrip() {
        let ping = serverbound::PingRequest { time: i64::MIN };
        let bytes = rapidbot_buf::to_bytes(&ping);
        assert_eq!(bytes.len(), 8);
        assert_eq!(
            serverbound::PingRequest::decode(&mut bytes.as_slice()),
            Ok(ping)
        );
        assert!(matches!(
            serverbound::PingRequest::decode(&mut bytes[..7].as_ref()),
            Err(DecodeError::UnexpectedEof)
        ));

        let pong = clientbound::PongResponse { time: i64::MAX };
        let bytes = rapidbot_buf::to_bytes(&pong);
        assert_eq!(clientbound::PongResponse::from_body(&bytes), Ok(pong));
    }

    #[test]
    fn status_response_roundtrips_json() {
        let packet = clientbound::StatusResponse {
            json: r#"{"players":{"online":0,"max":20}}"#.into(),
        };
        let bytes = rapidbot_buf::to_bytes(&packet);
        assert_eq!(
            clientbound::StatusResponse::decode(&mut bytes.as_slice()),
            Ok(packet)
        );
        // Truncated mid-string.
        assert!(clientbound::StatusResponse::decode(&mut bytes[..3].as_ref()).is_err());
    }
}
