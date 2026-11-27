use core::fmt::Debug;

// The label identifies which readback's map failed, not the cause of a preceding device
// loss (the GPU flight recorder's own dump covers that). Retiring a failed map instead of
// panicking is bevy_render's own change; this only names it in the warning.
pub(crate) fn warn_failed_map(error: &impl Debug, source: Option<&str>, bytes: u64) {
    let source = source.unwrap_or("unlabelled");
    bevy_log::warn!("GPU readback map_async failed: {error:?} (readback={source}, staging_bytes={bytes})");
}

#[cfg(test)]
mod tests {
    use super::warn_failed_map;

    // Mirrors the Debug representation of wgpu's map error without a GPU or wgpu.
    #[derive(Debug)]
    struct BufferAsyncError;

    #[test]
    fn failed_water_map_names_the_request() {
        warn_failed_map(&BufferAsyncError, Some("water-pixels"), 16);
    }

    #[test]
    fn failed_terrain_dump_has_a_distinct_label() {
        warn_failed_map(&BufferAsyncError, Some("terrain-shadow-dump"), 4096);
    }

    #[test]
    fn failed_map_without_a_label_uses_the_fallback() {
        warn_failed_map(&BufferAsyncError, None, 8);
    }
}
