// Neutral sentinel stub for 3592426e3e9142d8 (compute: Primary_GatherVBuffer_WithFar).
//
// Replaces the 8 TraceRayInline RT walks when LARP_SOFT_RT_PRIMARY_GATHER_NEUTRAL=1.
// Writes the native invalid-surface sentinel values derived directly from
// shaders/replace/3592426e3e9142d8.compute.hlsl (_4181 == 1023u, _4202 == 0,
// _8783 == true) without touching atomic counters (rwraw_5_288/352/384) or
// global streaming/feedback buffers (rwbuf_5_256, rwbuf_4_2912, rwbuf_5_416).

ByteAddressBuffer table_lists : register(t252, space1);
ByteAddressBuffer view_shifts : register(t253, space1);
cbuffer _58_60 : register(b0, space0)
{
    float4 _60_m0[5] : packoffset(c0);
};

Buffer<float4> heap_Buffer_float4(uint i) { Buffer<float4> r = ResourceDescriptorHeap[i]; return r; }
ByteAddressBuffer heap_ByteAddressBuffer(uint i) { ByteAddressBuffer r = ResourceDescriptorHeap[i]; return r; }
RWBuffer<float4> heap_RWBuffer_float4(uint i) { RWBuffer<float4> r = ResourceDescriptorHeap[i]; return r; }
RWTexture2D<float4> heap_RWTexture2D_float4(uint i) { RWTexture2D<float4> r = ResourceDescriptorHeap[i]; return r; }

[WaveSize(32)]
[numthreads(32, 1, 1)]
void main(uint3 gl_WorkGroupID : SV_GroupID, uint gl_LocalInvocationIndex : SV_GroupIndex)
{
    uint4 _80 = asuint(_60_m0[3u]);
    uint _82 = gl_WorkGroupID.x + _80.x;
    uint _85 = WaveReadLaneFirst(gl_LocalInvocationIndex);
    uint _90 = (_85 & 4294967264u) + WaveGetLaneIndex();
    uint4 _99 = asuint(_60_m0[1u]);
    uint _100 = _99.y;
    uint _101 = _99.x;

    uint slot_4_640 = asuint(asfloat(table_lists.Load<uint>(((_101 + 640u) >> 5u) << 2u)));
    uint shift_4_640 = asuint(asfloat(view_shifts.Load<uint>((min((min(slot_4_640, 2097151u) << 2u), 2147483584u) >> 2u) * 4 + 0)));
    uint _209 = 1416u + shift_4_640;
    uint hslot_4_640 = min(slot_4_640, 999999u);
    ByteAddressBuffer raw_4_640 = heap_ByteAddressBuffer(hslot_4_640);
    uint _218 = asuint(asfloat(raw_4_640.Load<uint>((_209 >> 2u) * 4 + 0)));
    uint _222 = (_218 * _218) >> 5u;
    uint _279 = _218 >> 3u;
    if (_218 == 0u || _222 == 0u || _279 == 0u)
    {
        return;
    }

    uint probe_list_idx = _82 / _222;
    uint wave_in_probe = _82 % _222;

    uint slot_5_0 = asuint(asfloat(table_lists.Load<uint>((_100 >> 5u) << 2u)));
    uint hslot_5_0 = min(slot_5_0, 999999u);
    Buffer<float4> buf_5_0 = heap_Buffer_float4(hslot_5_0);
    float4 _274 = buf_5_0.Load(min(probe_list_idx, 134217727u));
    uint _492 = asuint(_274.y);

    uint _312 = ((wave_in_probe % _279) << 3u) + (_90 % 8u);
    uint _318 = ((wave_in_probe / _279) << 2u) + ((_90 / 8u) % 4u);

    // 1. rwbuf_5_320: native invalid-surface output (_6399 = 33u, _6404 = 132u).
    uint _6403 = (((_218 * _492) * _218) + _312) + (_218 * _318);
    uint _6408 = (_6403 << 2u) + (_6403 << 1u);
    uint slot_5_320 = asuint(asfloat(table_lists.Load<uint>(((_100 + 320u) >> 5u) << 2u)));
    uint hslot_5_320 = min(slot_5_320, 999999u);
    RWBuffer<float4> rwbuf_5_320 = heap_RWBuffer_float4(hslot_5_320);
    rwbuf_5_320[min(_6408, 134217727u)] = 0.0f.xxxx;
    rwbuf_5_320[min((1u | _6408), 134217727u)] = 0.0f.xxxx;
    rwbuf_5_320[min((2u + _6408), 134217727u)] = asfloat(33u).xxxx;
    rwbuf_5_320[min((3u + _6408), 134217727u)] = asfloat(132u).xxxx;
    rwbuf_5_320[min((4u + _6408), 134217727u)] = 0.0f.xxxx;
    rwbuf_5_320[min((5u + _6408), 134217727u)] = 0.0f.xxxx;

    // 2. rwtex_5_480: probe atlas texel + 1 px mirrored borders set to 0.0f.
    uint _7220 = _218;
    uint _7221 = _7220 + 2u;
    uint _7222 = _7221 * (_492 & 127u);
    uint _7223 = _7221 * (_492 >> 7u);
    uint _7224 = _7222 + 1u;
    uint _7225 = _7223 + 1u;
    float4 zero_depth = float4(0.0f, 0.0f, 0.0f, 0.0f);
    uint slot_5_480 = asuint(asfloat(table_lists.Load<uint>(((_100 + 480u) >> 5u) << 2u)));
    uint hslot_5_480 = min(slot_5_480, 999999u);
    RWTexture2D<float4> rwtex_5_480 = heap_RWTexture2D_float4(hslot_5_480);
    rwtex_5_480[uint2(_7224 + _312, _7225 + _318)] = zero_depth;
    if (0u == _312)
    {
        uint _7241 = _7220 + _7225;
        rwtex_5_480[uint2(_7222, (~_318) + _7241)] = zero_depth;
        if (0u == _318)
        {
            rwtex_5_480[uint2(_7220 + _7224, _7241)] = zero_depth;
        }
        if ((_7220 + 4294967295u) == _318)
        {
            rwtex_5_480[uint2(_7220 + _7224, _7223)] = zero_depth;
        }
    }
    bool _7279 = 0u == _318;
    if (_7279)
    {
        rwtex_5_480[uint2((~_312) + (_7220 + _7224), _7223)] = zero_depth;
    }
    uint _7293 = _7220 + 4294967295u;
    if (_7293 == _312)
    {
        uint _7295 = _7220 + _7225;
        rwtex_5_480[uint2(_7220 + _7224, (~_318) + _7295)] = zero_depth;
        if (_7293 == _318)
        {
            rwtex_5_480[uint2(_7222, _7223)] = zero_depth;
        }
        if (_7279)
        {
            rwtex_5_480[uint2(_7222, _7295)] = zero_depth;
        }
    }
    if (_7293 == _318)
    {
        rwtex_5_480[uint2((~_312) + (_7220 + _7224), _7220 + _7225)] = zero_depth;
    }

    // 3. rwbuf_5_224: native invalid-surface V-buffer sentinel words:
    //    word0 = 0xf8003c00u (_4172=31, half(|-1.0|)=0x3c00)
    //    word1 = 0xfffe03ffu (_4184=0xffffffff, _4181=1023)
    //    word2 = 0x0ffff800u (_4183=0xffffffff, bit31=0 [_7345=false], bit30=0 [_7346=false])
    uint _7979 = ((_218 * _318) + _312) + ((_218 * _492) * _218);
    uint _7994 = (_7979 << 1u) + _7979;
    uint slot_5_224 = asuint(asfloat(table_lists.Load<uint>(((_100 + 224u) >> 5u) << 2u)));
    uint hslot_5_224 = min(slot_5_224, 999999u);
    RWBuffer<float4> rwbuf_5_224 = heap_RWBuffer_float4(hslot_5_224);
    rwbuf_5_224[min(_7994, 134217727u)] = asfloat(0xf8003c00u).xxxx;
    rwbuf_5_224[min((1u + _7994), 134217727u)] = asfloat(0xfffe03ffu).xxxx;
    rwbuf_5_224[min((2u + _7994), 134217727u)] = asfloat(0x0ffff800u).xxxx;
}
