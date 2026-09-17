/// Unit tests for GPU config parsing and backend selection.
///
/// These tests verify that the RepairConfig GPU fields are correctly
/// populated and that GpuBackend variants are properly compared.
#[cfg(test)]
mod tests {
    use stl23mf::repair::{GpuBackend, RepairConfig};

    #[test]
    fn default_config_has_gpu_disabled() {
        let cfg = RepairConfig::default();
        assert!(!cfg.use_gpu, "GPU should be disabled by default");
        assert_eq!(
            cfg.gpu_backend,
            GpuBackend::Auto,
            "Default backend should be Auto"
        );
    }

    #[test]
    fn config_can_enable_gpu_cuda() {
        let cfg = RepairConfig {
            use_gpu: true,
            gpu_backend: GpuBackend::Cuda,
            ..RepairConfig::default()
        };
        assert!(cfg.use_gpu);
        assert_eq!(cfg.gpu_backend, GpuBackend::Cuda);
    }

    #[test]
    fn config_can_enable_gpu_vulkan() {
        let cfg = RepairConfig {
            use_gpu: true,
            gpu_backend: GpuBackend::Vulkan,
            ..RepairConfig::default()
        };
        assert!(cfg.use_gpu);
        assert_eq!(cfg.gpu_backend, GpuBackend::Vulkan);
    }

    #[test]
    fn gpu_backend_auto_is_default() {
        let backend = GpuBackend::default();
        assert_eq!(backend, GpuBackend::Auto);
    }
}
