use crate::{
    Game,
    retail::{data, field},
};
impl Game {
    pub(crate) fn rememberClosedSocket(&self, socket: i32, port: u16) {
        self.put_i32(
            (data::closedSockets + self.i32(data::closedCount) * 8) + field::ClosedSocket_socket,
            socket,
        );
        self.put_u16(
            (data::closedSockets + self.i32(data::closedCount) * 8) + field::ClosedSocket_port,
            port,
        );
        self.put_i32(
            data::closedCount,
            self.i32(data::closedCount).wrapping_add(1),
        );
        self.cancelSocketRequests(socket, port);
        self.removeFinishedRequests();
    }
    pub(crate) fn cancelSocketRequests(&self, socket: i32, port: u16) {
        let mut request: i32 = self.i32(data::requestHead);
        'cycle1: while request != 0 {
            if self.i32(data::requestCancels + self.i32(request + field::PeerRequest_kind) * 4) != 0
            {
                self.dispatch(
                    self.i32(
                        data::requestCancels + self.i32(request + field::PeerRequest_kind) * 4,
                    ),
                    &[request as i32, socket as i32, port as i32],
                );
            }
            request = self.i32(request + field::PeerRequest_next);
        }
    }
    pub(crate) fn removeFinishedRequests(&self) {
        let mut next: i32 = 0;
        let mut request: i32 = self.i32(data::requestHead);
        let mut prev: i32 = 0;
        'cycle1: while request != 0 {
            next = self.i32(request + field::PeerRequest_next);
            if self.i32(request + field::PeerRequest_finished) != 0 {
                self.put_i32(request + field::PeerRequest_finished, 0);
                if request == self.i32(data::requestHead) {
                    self.put_i32(
                        data::requestHead,
                        self.i32(request + field::PeerRequest_next),
                    );
                }
                if prev != 0 {
                    self.put_i32(
                        prev + field::PeerRequest_next,
                        self.i32(request + field::PeerRequest_next),
                    );
                }
                self.put_i32(request + field::PeerRequest_next, 0);
                self.put_i32(request + field::PeerRequest_kind, 0);
            } else {
                prev = request
            }
            request = next;
        }
    }
    pub(crate) fn updatePeerRequests(&self) {
        let mut request: i32 = 0;
        let mut i: i32 = 0;
        if self.i32(data::closedCount) > 0 {
            'cycle1: while i < self.i32(data::closedCount) {
                self.cancelSocketRequests(
                    self.i32((data::closedSockets + i * 8) + field::ClosedSocket_socket),
                    self.u16((data::closedSockets + i * 8) + field::ClosedSocket_port),
                );
                i = i.wrapping_add(1);
            }
            self.removeFinishedRequests();
            self.put_i32(data::closedCount, 0);
        }
        self.put_u32(data::transfersThisFrame, 0);
        request = self.i32(data::requestHead);
        'cycle2: while request != 0 {
            self.dispatch(
                self.i32(data::requestUpdates + self.i32(request + field::PeerRequest_kind) * 4),
                &[request as i32],
            );
            request = self.i32(request + field::PeerRequest_next);
        }
        self.removeFinishedRequests();
    }
}
