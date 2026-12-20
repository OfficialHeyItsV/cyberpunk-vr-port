// Adapter for the standalone WARP parity test. The port calls the Rust function
// directly from cvr-render, so its former C++ facade no longer exists in the DLL.
#include "Framegen/FrameCapture.hpp"
#include <atomic>
#include <cstddef>
#include <cstdint>

#if !CVR_RUST_TEST_FACADES || !CVR_RUST_VRIK
#error "Only the Rust capture test links this file"
#endif

extern "C" __declspec(dllexport) std::atomic<int32_t> CyberpunkVR_FramegenCapture{0};

namespace cvr::framegen {
namespace {
// The repr(C) input in cvr-gpu/src/frame_capture.rs. Resources are borrowed
// through CaptureFrame. The switch is static because the writer outlives it.
struct CaptureEye {
    ID3D12Resource* depth;
    ID3D12Resource* motion;
    const CameraData* camera;
    const EyeCamera* eye;
    uint64_t poseId;
    uint32_t frameId;
    bool hasMotion;
};
static_assert(sizeof(CaptureEye) == 48 && offsetof(CaptureEye, poseId) == 32 &&
              offsetof(CaptureEye, frameId) == 40 && offsetof(CaptureEye, hasMotion) == 44);
extern "C" void cvr_gpu_framegen_capture_frame(const std::atomic<int32_t>*,
    ID3D12Device*, ID3D12CommandQueue*, ID3D12Resource* const*, const CaptureEye*);
}

void CaptureFrame(ID3D12Device* device, ID3D12CommandQueue* queue, ID3D12Resource* const colors[2],
                  const std::shared_ptr<const Inputs> (&inputs)[2], const EyePair (&cameras)[2]) {
    CaptureEye eyes[2]{};
    for (unsigned i = 0; i < 2; ++i) {
        const auto& in = *inputs[i];
        eyes[i] = {in.depth.Get(), in.motion.Get(), &in.camera, &cameras[i].current,
                   in.poseId, in.frameId, in.hasMotion};
    }
    cvr_gpu_framegen_capture_frame(&CyberpunkVR_FramegenCapture, device, queue, colors, eyes);
}
} // namespace cvr::framegen
