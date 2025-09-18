use std::ptr;
use std::thread;
use std::time::Duration;
use windows::{
    core::*,
    Win32::Foundation::*,
    Win32::Media::Audio::CoreAudio::*,
    Win32::Media::Audio::*,
    Win32::System::Com::*,
    Win32::System::Threading::*,
};

const REFTIMES_PER_SEC: u64 = 10_000_000;
const REFTIMES_PER_MILLISEC: u64 = 10_000;

fn main() -> Result<()> {
    unsafe {
        // Initialize COM
        CoInitializeEx(None, COINIT_MULTITHREADED)?;
        
        println!("Initializing WASAPI loopback audio capture...");
        
        // Create device enumerator
        let enumerator: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        
        // Get default audio endpoint (speakers/headphones)
        let device = enumerator.GetDefaultAudioEndpoint(eRender, eConsole)?;
        
        // Get device name for logging
        let property_store = device.OpenPropertyStore(STGM_READ)?;
        let device_name = get_device_name(&property_store)?;
        println!("Capturing audio from device: {}", device_name);
        
        // Activate audio client in loopback mode
        let audio_client: IAudioClient = device.Activate(CLSCTX_ALL, None)?;
        
        // Get mix format
        let mix_format = audio_client.GetMixFormat()?;
        let wave_format = *mix_format;
        
        println!("Audio format:");
        println!("  Sample Rate: {} Hz", wave_format.nSamplesPerSec);
        println!("  Channels: {}", wave_format.nChannels);
        println!("  Bits per Sample: {}", wave_format.wBitsPerSample);
        println!("  Block Align: {}", wave_format.nBlockAlign);
        
        // Initialize audio client for loopback capture
        let buffer_duration = REFTIMES_PER_SEC / 100; // 10ms buffer
        audio_client.Initialize(
            AUDCLNT_SHAREMODE_SHARED,
            AUDCLNT_STREAMFLAGS_LOOPBACK,
            buffer_duration as i64,
            0,
            mix_format,
            None,
        )?;
        
        // Get capture client
        let capture_client: IAudioCaptureClient = audio_client.GetService()?;
        
        // Start audio capture
        audio_client.Start()?;
        println!("Audio capture started. Press Ctrl+C to stop.\n");
        
        // Capture loop
        let mut frame_count = 0u64;
        let mut total_samples = 0u64;
        
        loop {
            // Get available packet count
            let packet_length = capture_client.GetNextPacketSize()?;
            
            if packet_length > 0 {
                // Get buffer
                let mut data_ptr = ptr::null_mut();
                let mut num_frames_available = 0u32;
                let mut flags = 0u32;
                
                let hr = capture_client.GetBuffer(
                    &mut data_ptr,
                    &mut num_frames_available,
                    &mut flags,
                    None,
                    None,
                );
                
                if hr.is_ok() && !data_ptr.is_null() && num_frames_available > 0 {
                    // Process audio data
                    let bytes_per_frame = wave_format.nBlockAlign as usize;
                    let buffer_size = num_frames_available as usize * bytes_per_frame;
                    
                    // Create slice from raw pointer
                    let audio_buffer = std::slice::from_raw_parts(data_ptr as *const u8, buffer_size);
                    
                    // Log audio data statistics
                    let mut sum: f64 = 0.0;
                    let mut max_sample: i16 = 0;
                    
                    // Process as 16-bit samples (assuming PCM format)
                    if wave_format.wBitsPerSample == 16 {
                        for chunk in audio_buffer.chunks_exact(2) {
                            let sample = i16::from_le_bytes([chunk[0], chunk[1]]);
                            sum += (sample as f64).abs();
                            max_sample = max_sample.max(sample.abs());
                        }
                        
                        let avg_amplitude = sum / (num_frames_available as f64 * wave_format.nChannels as f64);
                        let volume_percent = (avg_amplitude / 32767.0) * 100.0;
                        
                        frame_count += 1;
                        total_samples += num_frames_available as u64;
                        
                        // Log every 10th frame to avoid spam
                        if frame_count % 10 == 0 {
                            println!(
                                "Frame {}: {} samples, Avg Volume: {:.2}%, Peak: {}, Total Samples: {}",
                                frame_count,
                                num_frames_available,
                                volume_percent,
                                max_sample,
                                total_samples
                            );
                        }
                    } else {
                        // For other bit depths, just log basic info
                        println!(
                            "Frame {}: {} samples ({} bytes), Format: {} bits",
                            frame_count,
                            num_frames_available,
                            buffer_size,
                            wave_format.wBitsPerSample
                        );
                    }
                    
                    // Release buffer
                    capture_client.ReleaseBuffer(num_frames_available)?;
                }
            }
            
            // Small sleep to prevent 100% CPU usage while maintaining tight loop
            thread::sleep(Duration::from_millis(1));
        }
    }
}

unsafe fn get_device_name(property_store: &IPropertyStore) -> Result<String> {
    let mut prop_variant = std::mem::zeroed();
    property_store.GetValue(&PKEY_Device_FriendlyName, &mut prop_variant)?;
    
    if prop_variant.Anonymous.Anonymous.vt == VT_LPWSTR.0 as u16 {
        let pwstr = PWSTR(prop_variant.Anonymous.Anonymous.Anonymous.pwszVal);
        let name = pwstr.to_string()?;
        PropVariantClear(&mut prop_variant)?;
        Ok(name)
    } else {
        Ok("Unknown Device".to_string())
    }
}
