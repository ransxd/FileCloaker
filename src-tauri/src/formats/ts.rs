use std::path::Path;

use rand::Rng;

use crate::config::AnonymizeConfig;
use crate::error::AnonymizeError;
use crate::formats::{AnonymizeReport, FileAnonymizer};

pub struct TsAnonymizer;

const TS_PACKET_SIZE: usize = 188;
const TS_SYNC_BYTE: u8 = 0x47;
const NULL_PID: u16 = 0x1FFF;

impl FileAnonymizer for TsAnonymizer {
    fn anonymize(path: &Path, config: &AnonymizeConfig) -> Result<AnonymizeReport, AnonymizeError> {
        let mut data = std::fs::read(path)?;
        let mut report = AnonymizeReport::new();

        // Verify TS sync
        if data.len() < TS_PACKET_SIZE * 3
            || data[0] != TS_SYNC_BYTE
            || data[TS_PACKET_SIZE] != TS_SYNC_BYTE
        {
            return Err(AnonymizeError::FormatParsing {
                format: "MPEG-TS".into(),
                detail: "Invalid TS sync bytes".into(),
            });
        }

        let mut rng = rand::thread_rng();
        let packet_count = data.len() / TS_PACKET_SIZE;
        let mut modified_packets = 0;

        for i in 0..packet_count {
            let pkt_offset = i * TS_PACKET_SIZE;
            if pkt_offset + TS_PACKET_SIZE > data.len() {
                break;
            }

            // Check sync byte
            if data[pkt_offset] != TS_SYNC_BYTE {
                continue;
            }

            // Extract PID (13 bits from bytes 1-2)
            let pid = (((data[pkt_offset + 1] & 0x1F) as u16) << 8) | data[pkt_offset + 2] as u16;

            if config.modify_container_padding {
                // Randomize null packet payloads
                if pid == NULL_PID {
                    for j in 4..TS_PACKET_SIZE {
                        data[pkt_offset + j] = rng.gen();
                    }
                    modified_packets += 1;
                    continue;
                }

                // Randomize adaptation field stuffing bytes
                let adaptation_field_control = (data[pkt_offset + 3] >> 4) & 0x03;
                if adaptation_field_control == 2 || adaptation_field_control == 3 {
                    // Has adaptation field
                    let af_length = data[pkt_offset + 4] as usize;
                    if af_length > 0 && pkt_offset + 5 + af_length <= data.len() {
                        // The adaptation field has: 1 byte flags, then optional fields,
                        // then stuffing bytes (0xFF). Find stuffing bytes and randomize.
                        let flags = data[pkt_offset + 5];
                        let mut af_data_len = 1; // flags byte

                        // PCR: 6 bytes
                        if flags & 0x10 != 0 {
                            af_data_len += 6;
                        }
                        // OPCR: 6 bytes
                        if flags & 0x08 != 0 {
                            af_data_len += 6;
                        }
                        // Splice countdown: 1 byte
                        if flags & 0x04 != 0 {
                            af_data_len += 1;
                        }
                        // Transport private data
                        if flags & 0x02 != 0 {
                            let priv_data_offset = pkt_offset + 5 + af_data_len;
                            if priv_data_offset < data.len() {
                                let priv_len = data[priv_data_offset] as usize;
                                af_data_len += 1 + priv_len;
                            }
                        }

                        // Stuffing bytes start after actual adaptation field data
                        let stuffing_start = pkt_offset + 5 + af_data_len;
                        let stuffing_end = pkt_offset + 5 + af_length;
                        if stuffing_start < stuffing_end && stuffing_end <= data.len() {
                            for j in stuffing_start..stuffing_end {
                                data[j] = rng.gen();
                            }
                            modified_packets += 1;
                        }
                    }
                }
            }
        }

        if modified_packets > 0 {
            report.add_modification(format!(
                "Randomized {} TS packet padding/null payloads",
                modified_packets
            ));
        }

        // Append null packets (in multiples of 188 bytes)
        if config.modify_container_padding {
            let null_packets_to_add = rng.gen_range(1..4);
            for _ in 0..null_packets_to_add {
                let mut null_pkt = vec![0u8; TS_PACKET_SIZE];
                null_pkt[0] = TS_SYNC_BYTE;
                null_pkt[1] = 0x1F; // PID high bits = 0x1F
                null_pkt[2] = 0xFF; // PID low bits = 0xFF (NULL PID = 0x1FFF)
                null_pkt[3] = 0x10; // payload only, no adaptation field
                // Fill payload with random data
                for j in 4..TS_PACKET_SIZE {
                    null_pkt[j] = rng.gen();
                }
                data.extend_from_slice(&null_pkt);
            }
            report.add_modification(format!("Appended {} null TS packets", null_packets_to_add));
        }

        // Atomic write
        let parent = path.parent().unwrap_or(Path::new("."));
        let temp_path = parent.join(format!(
            ".tmp.{}.{}",
            uuid::Uuid::new_v4(),
            path.file_name().unwrap_or_default().to_string_lossy()
        ));
        std::fs::write(&temp_path, &data)?;
        std::fs::rename(&temp_path, path).map_err(|e| {
            let _ = std::fs::remove_file(&temp_path);
            e
        })?;

        Ok(report)
    }

    fn supports_trailing_bytes() -> bool {
        false // TS expects 188-byte alignment, use null packets instead
    }
}
