// Standalone MO2 compatibility overlay. This module deliberately registers no
// render passes. Disabling the overlay restores the original exposure plugin.
#include <RED4ext/Common.hpp>
#include <RED4ext/Api/ApiVersion.hpp>
#include <RED4ext/Api/v1/PluginInfo.hpp>
#include <RED4ext/Api/v1/Runtime.hpp>
#include <RED4ext/Api/v1/Version.hpp>
#include <RED4ext/Api/v1/EMainReason.hpp>
#include <RED4ext/Api/v1/Sdk.hpp>

using namespace RED4ext::v1;
RED4EXT_C_EXPORT uint32_t RED4EXT_CALL Supports() {
    return RED4EXT_API_VERSION_1;
}
RED4EXT_C_EXPORT void RED4EXT_CALL Query(PluginInfo* info) {
    info->name = L"VR Sights - Clear Screens compatibility";
    info->author = L"VR Sights";
    info->version = RED4EXT_V1_SEMVER(1, 0, 0);
    info->runtime = RED4EXT_V1_RUNTIME_VERSION_2_50;
    info->sdk = RED4EXT_V1_SDK_VERSION_CURRENT;
}
RED4EXT_C_EXPORT bool RED4EXT_CALL Main(PluginHandle handle, EMainReason reason, const Sdk* sdk) {
    if (reason == EMainReason::Load && sdk && sdk->logger) {
        sdk->logger->Info(handle, "VR profile uses collimated optics. Clear Screens exposure mask is disabled in this profile.");
    }
    return true;
}
