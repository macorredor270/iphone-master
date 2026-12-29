//! Live HEVC screen stream over USB (`com.apple.coredevice.displayservice`).

use std::time::{Duration, Instant};

use idevice::core_device::{
    build_frame_ack, build_keyframe_request, build_liveness, build_rctl, build_screen_audio_offer,
    build_screen_video_offer, build_start_audio_parameters, build_start_video_parameters, is_rtcp,
    CallInfoBlob, DisplayServiceClient, HevcDepacketizer, ReportBlock, RtpPacket,
};
use idevice::services::core_device_proxy::CoreDeviceProxy;
use idevice::services::rsd::RsdHandshake;
use idevice::tcp::handle::{AdapterHandle, UdpSocketHandle};
use idevice::{IdeviceService, ReadWrite};
use tokio::time::{interval, Interval, MissedTickBehavior};

use crate::control::Control;
use crate::{connect_provider, IosError};

/// What we support as controller; a larger mask makes the device negotiate an invalid config.
const CLIENT_SUPPORTED_FEATURES: u64 = 140;
const MAIN_DISPLAY: i64 = 1;
const AUDIO_SENDER_PORT: u16 = 50000;
const VIDEO_SENDER_PORT: u16 = 50001;
const CNAME: &str = "iphone-master";

pub struct VideoStream {
    client: DisplayServiceClient<Box<dyn ReadWrite>>,
    video_udp: UdpSocketHandle,
    // The device ties the session to the audio stream, so its socket must stay bound.
    _audio_udp: UdpSocketHandle,
    _handle: AdapterHandle,
    depacketizer: HevcDepacketizer,
    feedback: Interval,
    last_liveness: Instant,
    started: Instant,
    our_ssrc: u32,
    media_ssrc: Option<u32>,
    first_seq: u16,
    highest_seq: u16,
    seq_cycles: u32,
    frames: u16,
    fir_seq: u8,
}

fn protocol(step: &str) -> impl Fn(idevice::IdeviceError) -> IosError + '_ {
    move |e| IosError::Protocol(format!("{step}: {e}"))
}

impl VideoStream {
    /// Also returns the channel that controls the phone, or why it is not available.
    pub async fn connect(
        udid: Option<String>,
    ) -> Result<(Self, Result<Control, String>), IosError> {
        let (provider, _dev) = connect_provider(udid.as_deref()).await?;
        let proxy = CoreDeviceProxy::connect(&provider)
            .await
            .map_err(protocol("CoreDeviceProxy"))?;
        let rsd_port = proxy.tunnel_info().server_rsd_port;
        let mut handle = proxy
            .create_software_tunnel()
            .map_err(protocol("Túnel USB"))?
            .to_async_handle();
        let rsd_stream = handle
            .connect(rsd_port)
            .await
            .map_err(|e| IosError::Protocol(format!("RSD {rsd_port}: {e}")))?;
        let mut handshake = RsdHandshake::new(rsd_stream)
            .await
            .map_err(protocol("RSD"))?;
        let mut client: DisplayServiceClient<Box<dyn ReadWrite>> =
            handshake.connect(&mut handle).await.map_err(protocol(
                "Este iPhone no ofrece vídeo en directo (displayservice)",
            ))?;

        let bind = |e: std::io::Error| IosError::Protocol(format!("UDP: {e}"));
        let audio_udp = handle.bind_udp(0).await.map_err(bind)?;
        let video_udp = handle.bind_udp(0).await.map_err(bind)?;
        let host = handle.host_ip().to_string();
        let device = handle.peer_ip().to_string();
        let call_info = CallInfoBlob {
            client_version: 1,
            device_type: "Mac17,7".into(),
            framework_version: "2205.3.1".into(),
            os_version: "25F71".into(),
            ..Default::default()
        };
        let session = uuid::Uuid::new_v4();
        let call_id = || uuid::Uuid::new_v4().to_string().to_uppercase();

        // Audio first: the device rejects video without an open screen-sharing session.
        let offer = build_screen_audio_offer(&call_id(), &call_info)
            .map_err(protocol("Oferta de audio"))?;
        client
            .start_media_stream(build_start_audio_parameters(
                &host,
                audio_udp.local_port(),
                &device,
                AUDIO_SENDER_PORT,
                offer,
                CLIENT_SUPPORTED_FEATURES,
                session,
            ))
            .await
            .map_err(protocol("Inicio de sesión de pantalla"))?;

        let our_ssrc = uuid::Uuid::new_v4().as_u128() as u32;
        let offer = build_screen_video_offer(&call_id(), &call_info, our_ssrc)
            .map_err(protocol("Oferta de vídeo"))?;
        client
            .start_media_stream(build_start_video_parameters(
                &host,
                video_udp.local_port(),
                &device,
                VIDEO_SENDER_PORT,
                offer,
                CLIENT_SUPPORTED_FEATURES,
                MAIN_DISPLAY,
                session,
            ))
            .await
            .map_err(protocol("Inicio de vídeo"))?;

        let control = async {
            Ok(Control {
                touch: handshake.connect(&mut handle).await?,
                indigo: handshake.connect(&mut handle).await?,
            })
        }
        .await
        .map_err(|e: idevice::IdeviceError| format!("Este iPhone no deja controlarlo: {e}"));

        let mut feedback = interval(Duration::from_millis(50));
        feedback.set_missed_tick_behavior(MissedTickBehavior::Skip);
        let stream = Self {
            client,
            video_udp,
            _audio_udp: audio_udp,
            _handle: handle,
            depacketizer: HevcDepacketizer::new(),
            feedback,
            last_liveness: Instant::now(),
            started: Instant::now(),
            our_ssrc,
            media_ssrc: None,
            first_seq: 0,
            highest_seq: 0,
            seq_cycles: 0,
            frames: 0,
            fir_seq: 0,
        };
        Ok((stream, control))
    }

    /// Next Annex-B access unit, or `None` on a feedback tick (the device sends nothing while
    /// the screen is still). Returns within 50 ms.
    pub async fn next_frame(&mut self) -> Result<Option<Vec<u8>>, IosError> {
        loop {
            let datagram = tokio::select! {
                biased;
                dg = self.video_udp.recv() => {
                    dg.map_err(|e| IosError::Protocol(format!("Conexión USB cerrada: {e}")))?
                }
                _ = self.feedback.tick() => {
                    self.send_feedback().await?;
                    return Ok(None);
                }
            };
            if is_rtcp(&datagram.data) {
                continue;
            }
            let Some(packet) = RtpPacket::parse(&datagram.data) else {
                continue;
            };
            self.track_sequence(packet.ssrc, packet.sequence_number);
            self.depacketizer
                .push(packet.sequence_number, packet.timestamp, packet.payload);
            if packet.marker {
                self.frames = self.frames.wrapping_add(1);
                self.send(build_frame_ack(self.our_ssrc, packet.timestamp))
                    .await?;
                let frame = self.depacketizer.take_output();
                if !frame.is_empty() {
                    return Ok(Some(frame));
                }
            }
        }
    }

    /// Asks for a key frame, so a recording can start mid-stream.
    pub async fn request_keyframe(&mut self) -> Result<(), IosError> {
        let Some(media_ssrc) = self.media_ssrc else {
            return Ok(());
        };
        self.fir_seq = self.fir_seq.wrapping_add(1);
        let request = build_keyframe_request(
            self.our_ssrc,
            CNAME,
            media_ssrc,
            &self.report(),
            self.fir_seq,
        );
        self.send(request).await
    }

    pub async fn stop(mut self) {
        let _ = tokio::time::timeout(Duration::from_secs(2), self.client.stop_media_stream()).await;
    }

    fn track_sequence(&mut self, ssrc: u32, seq: u16) {
        if self.media_ssrc != Some(ssrc) {
            self.media_ssrc = Some(ssrc);
            self.first_seq = seq;
            self.highest_seq = seq;
            self.seq_cycles = 0;
        } else if seq.wrapping_sub(self.highest_seq) < 0x8000 {
            if seq < self.highest_seq {
                self.seq_cycles += 1;
            }
            self.highest_seq = seq;
        }
    }

    fn report(&self) -> Vec<ReportBlock> {
        self.media_ssrc
            .map(|source_ssrc| ReportBlock {
                source_ssrc,
                highest_seq: (self.seq_cycles << 16) | self.highest_seq as u32,
                ..Default::default()
            })
            .into_iter()
            .collect()
    }

    async fn send_feedback(&mut self) -> Result<(), IosError> {
        if self.media_ssrc.is_none() {
            return Ok(());
        }
        self.send(build_rctl(
            self.our_ssrc,
            self.started.elapsed().as_millis() as u16,
            self.frames,
            self.highest_seq.wrapping_sub(self.first_seq),
        ))
        .await?;
        if self.last_liveness.elapsed() >= Duration::from_secs(1) {
            self.last_liveness = Instant::now();
            self.send(build_liveness(self.our_ssrc, CNAME, &self.report()))
                .await?;
        }
        Ok(())
    }

    async fn send(&self, data: Vec<u8>) -> Result<(), IosError> {
        self.video_udp
            .send_to(VIDEO_SENDER_PORT, data)
            .await
            .map_err(|e| IosError::Protocol(format!("Conexión USB cerrada: {e}")))
    }
}

#[cfg(test)]
mod hw_probe {
    use super::*;

    #[tokio::test]
    #[ignore = "needs an unlocked iPhone on USB"]
    async fn streams_video_from_connected_iphone() {
        let t0 = Instant::now();
        let (mut stream, control) = VideoStream::connect(None).await.expect("connect");
        println!("connected in {:?}", t0.elapsed());
        let (mut frames, mut bytes, mut first) = (0u32, Vec::new(), None);
        let begin = Instant::now();
        while begin.elapsed() < Duration::from_secs(6) {
            if let Some(frame) = stream.next_frame().await.expect("frame") {
                first.get_or_insert_with(|| t0.elapsed());
                frames += 1;
                bytes.extend(frame);
            }
        }
        // Volume down and up: proves the control channel and leaves the phone as it was.
        let (events, queue) = tokio::sync::mpsc::unbounded_channel();
        for (name, down) in [
            ("volume_down", true),
            ("volume_down", false),
            ("volume_up", true),
            ("volume_up", false),
        ] {
            let usage = crate::control::button_usage(name).expect("known button");
            let _ = events.send(crate::control::Input::Button { usage, down });
        }
        drop(events);
        control.expect("control").run(queue).await.expect("events");
        stream.stop().await;
        println!("first={first:?} frames={frames} bytes={}", bytes.len());
        if let Ok(path) = std::env::var("PROBE_OUT") {
            std::fs::write(path, &bytes).expect("write");
        }
        assert!(frames > 0);
    }
}
