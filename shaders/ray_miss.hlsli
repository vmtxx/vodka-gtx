// Ray-miss shim: included before a replacement shader that traces rays, for the variants under
// `shader-replace/ray-miss/` (apps/larp/build.rs). A host without DXR tier 1.1 cannot create a
// pipeline that holds an inline ray query, so these variants trace nothing: every query ends
// with no hit, as it would against an empty structure.
//
// `RayQuery<flags>` becomes `LarpMissQuery<flags>`: Proceed() is false at once (no candidate),
// CommittedStatus() is COMMITTED_NOTHING and CommittedRayT() is the ray's t max, as D3D12
// gives them for a query that committed nothing. The candidate and committed getters are
// there only so the source compiles: a program reads them only after a candidate or a hit.
// A structure is a ByteAddressBuffer the query never reads, so the compiler drops it; the
// structure views stay in the interface and the host binds a buffer of its own there.

#ifndef LARP_RAY_MISS_HLSLI
#define LARP_RAY_MISS_HLSLI

template<uint QueryFlags>
struct LarpMissQuery {
    float tmin;
    float tmax;
    float3 origin;
    float3 direction;
    uint flags;

    void TraceRayInline(ByteAddressBuffer structure, uint rayFlags, uint mask, RayDesc ray) {
        tmin = ray.TMin;
        tmax = ray.TMax;
        origin = ray.Origin;
        direction = ray.Direction;
        flags = QueryFlags | rayFlags;
    }

    bool Proceed() { return false; }
    void Abort() {}
    void CommitNonOpaqueTriangleHit() {}
    void CommitProceduralPrimitiveHit(float t) {}

    uint RayFlags() { return flags; }
    float RayTMin() { return tmin; }
    float3 WorldRayOrigin() { return origin; }
    float3 WorldRayDirection() { return direction; }

    uint CandidateType() { return CANDIDATE_NON_OPAQUE_TRIANGLE; }
    bool CandidateProceduralPrimitiveNonOpaque() { return false; }
    uint CandidateInstanceIndex() { return 0; }
    uint CandidateInstanceID() { return 0; }
    uint CandidateInstanceContributionToHitGroupIndex() { return 0; }
    uint CandidateGeometryIndex() { return 0; }
    uint CandidatePrimitiveIndex() { return 0; }
    float CandidateTriangleRayT() { return tmax; }
    float2 CandidateTriangleBarycentrics() { return float2(0, 0); }
    bool CandidateTriangleFrontFace() { return false; }
    float3 CandidateObjectRayOrigin() { return origin; }
    float3 CandidateObjectRayDirection() { return direction; }
    float3x4 CandidateObjectToWorld3x4() { return (float3x4)0; }
    float4x3 CandidateObjectToWorld4x3() { return (float4x3)0; }
    float3x4 CandidateWorldToObject3x4() { return (float3x4)0; }
    float4x3 CandidateWorldToObject4x3() { return (float4x3)0; }

    uint CommittedStatus() { return COMMITTED_NOTHING; }
    uint CommittedInstanceIndex() { return 0; }
    uint CommittedInstanceID() { return 0; }
    uint CommittedInstanceContributionToHitGroupIndex() { return 0; }
    uint CommittedGeometryIndex() { return 0; }
    uint CommittedPrimitiveIndex() { return 0; }
    float CommittedRayT() { return tmax; }
    float2 CommittedTriangleBarycentrics() { return float2(0, 0); }
    bool CommittedTriangleFrontFace() { return false; }
    float3 CommittedObjectRayOrigin() { return origin; }
    float3 CommittedObjectRayDirection() { return direction; }
    float3x4 CommittedObjectToWorld3x4() { return (float3x4)0; }
    float4x3 CommittedObjectToWorld4x3() { return (float4x3)0; }
    float3x4 CommittedWorldToObject3x4() { return (float3x4)0; }
    float4x3 CommittedWorldToObject4x3() { return (float4x3)0; }
};

#define RayQuery LarpMissQuery
#define RaytracingAccelerationStructure ByteAddressBuffer

#endif
