// WASAPI process loopback includes only our owned Soloist PID and descendants.
// It observes, and changes nothing, until the equalizer has work to do. Then
// Soloist's own output is held at a level nobody hears, and what it plays is
// brought back up, shaped, and played from here. Endpoint volumes and the
// slider in Windows' volume mixer are never touched.
#define WIN32_LEAN_AND_MEAN
#define NOMINMAX
#include "audio.h"
#include <windows.h>
#include <mmdeviceapi.h>
#include <audioclient.h>
#include <audiopolicy.h>
#include <tlhelp32.h>
#ifdef __MINGW32__
// MinGW-w64 has WRL's ComPtr, but neither its RuntimeClass nor the process
// loopback parameters. These match audioclientactivationparams.h.
#include <wrl/client.h>
#include <atomic>
#include <new>
#define VIRTUAL_AUDIO_DEVICE_PROCESS_LOOPBACK L"VAD\\Process_Loopback"
enum PROCESS_LOOPBACK_MODE {
    PROCESS_LOOPBACK_MODE_INCLUDE_TARGET_PROCESS_TREE = 0,
    PROCESS_LOOPBACK_MODE_EXCLUDE_TARGET_PROCESS_TREE = 1
};
struct AUDIOCLIENT_PROCESS_LOOPBACK_PARAMS {
    DWORD TargetProcessId;
    PROCESS_LOOPBACK_MODE ProcessLoopbackMode;
};
enum AUDIOCLIENT_ACTIVATION_TYPE {
    AUDIOCLIENT_ACTIVATION_TYPE_DEFAULT = 0,
    AUDIOCLIENT_ACTIVATION_TYPE_PROCESS_LOOPBACK = 1
};
struct AUDIOCLIENT_ACTIVATION_PARAMS {
    AUDIOCLIENT_ACTIVATION_TYPE ActivationType;
    union { AUDIOCLIENT_PROCESS_LOOPBACK_PARAMS ProcessLoopbackParams; };
};
#else
#include <audioclientactivationparams.h>
#include <wrl.h>
#include <wrl/implements.h>
#endif
#include <algorithm>
#include <cmath>
#include <string>
#include <vector>
using namespace Microsoft::WRL;
namespace {
void check(HRESULT result) { if (FAILED(result)) throw result; }
struct Handle {
    HANDLE value = CreateEvent(nullptr, FALSE, FALSE, nullptr);
    ~Handle() { if (value) CloseHandle(value); }
    Handle(const Handle &) = delete;
    Handle() = default;
};
#ifdef __MINGW32__
// What RuntimeClass and FtmBase supply: reference counting, and the free
// threaded marshaler that lets Windows call back from any thread.
struct ActivationBase : IActivateAudioInterfaceCompletionHandler {
    std::atomic<ULONG> references{1};
    ComPtr<IUnknown> marshaler;
    virtual ~ActivationBase() = default;
    STDMETHODIMP QueryInterface(REFIID id, void **object) override {
        if (!object) return E_POINTER;
        *object = nullptr;
        if (id == __uuidof(IMarshal)) return marshaler ? marshaler->QueryInterface(id, object) : E_NOINTERFACE;
        if (id != __uuidof(IUnknown) && id != __uuidof(IAgileObject) && id != __uuidof(IActivateAudioInterfaceCompletionHandler)) return E_NOINTERFACE;
        *object = static_cast<IActivateAudioInterfaceCompletionHandler *>(this);
        AddRef();
        return S_OK;
    }
    STDMETHODIMP_(ULONG) AddRef() override { return ++references; }
    STDMETHODIMP_(ULONG) Release() override {
        const ULONG left = --references;
        if (!left) delete this;
        return left;
    }
};
template <class T> ComPtr<T> Make() {
    ComPtr<T> made;
    made.Attach(new (std::nothrow) T());
    if (made) check(CoCreateFreeThreadedMarshaler(made.Get(), &made->marshaler));
    return made;
}
#else
using ActivationBase = RuntimeClass<RuntimeClassFlags<ClassicCom>, IActivateAudioInterfaceCompletionHandler, FtmBase>;
#endif
struct Activation : ActivationBase {
    Handle done;
    HRESULT result = E_PENDING;
    ComPtr<IAudioClient> client;
    STDMETHODIMP ActivateCompleted(IActivateAudioInterfaceAsyncOperation *operation) override {
        ComPtr<IUnknown> object;
        HRESULT activated = E_FAIL;
        result = operation->GetActivateResult(&activated, &object);
        if (SUCCEEDED(result)) result = activated;
        if (SUCCEEDED(result)) result = object.As(&client);
        SetEvent(done.value);
        return S_OK;
    }
};
struct Capture {
    ComPtr<IAudioClient> client;
    ComPtr<IAudioCaptureClient> packets;
    Handle ready;
    ~Capture() { if (client) client->Stop(); }
};
constexpr UINT32 RATE = 48000;
constexpr UINT32 CHANNELS = 2;
WAVEFORMATEX wave() {
    WAVEFORMATEX format{};
    format.wFormatTag = WAVE_FORMAT_IEEE_FLOAT;
    format.nChannels = CHANNELS;
    format.nSamplesPerSec = RATE;
    format.wBitsPerSample = 32;
    format.nBlockAlign = CHANNELS * sizeof(float);
    format.nAvgBytesPerSec = RATE * CHANNELS * sizeof(float);
    return format;
}
// What is left of the source while we play its sound: 100 dB down. The audio
// engine works in 32-bit floats, so turning it back up loses nothing.
constexpr float HELD = 1e-5f;
// Anything louder than this did not come through a held session.
constexpr float LOUDEST = HELD * 4;
// How long a volume change may take to show in what is captured.
constexpr ULONGLONG SETTLE_MS = 80;

std::wstring name(IMMDevice *device) {
    LPWSTR id = nullptr;
    if (FAILED(device->GetId(&id)) || !id) return {};
    std::wstring name(id);
    CoTaskMemFree(id);
    return name;
}

// The sessions Soloist plays through, and their channel volumes. Windows
// remembers those per program, so they are always put back: when the
// equalizer rests, when the player stops, and at the next start if this
// program was killed before it could.
struct Source {
    struct Session {
        std::wstring id;
        ComPtr<IChannelAudioVolume> volume;
        std::vector<float> before;
    };
    DWORD pid;
    ComPtr<IMMDeviceEnumerator> devices;
    std::vector<Session> sessions;
    std::wstring device;
    explicit Source(DWORD pid) : pid(pid) {
        check(CoCreateInstance(__uuidof(MMDeviceEnumerator), nullptr, CLSCTX_ALL, IID_PPV_ARGS(&devices)));
    }
    ~Source() { release(); }

    std::vector<DWORD> family() const {
        std::vector<DWORD> found{pid};
        HANDLE all = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if (all == INVALID_HANDLE_VALUE) return found;
        PROCESSENTRY32W entry{};
        entry.dwSize = sizeof entry;
        for (BOOL more = Process32FirstW(all, &entry); more; more = Process32NextW(all, &entry))
            if (entry.th32ParentProcessID == pid) found.push_back(entry.th32ProcessID);
        CloseHandle(all);
        return found;
    }
    static std::vector<float> read(IChannelAudioVolume *volume) {
        UINT32 count = 0;
        if (FAILED(volume->GetChannelCount(&count)) || !count || count > 32) return {};
        std::vector<float> levels(count);
        return SUCCEEDED(volume->GetAllVolumes(count, levels.data())) ? levels : std::vector<float>{};
    }
    static bool low(const std::vector<float> &levels) {
        return !levels.empty() && std::all_of(levels.begin(), levels.end(), [](float level) { return level <= HELD * 2; });
    }
    // Looks for the sessions on every output there is. Whether there are any.
    bool search() {
        std::vector<Session> known = std::move(sessions);
        sessions.clear();
        const auto ours = family();
        ComPtr<IMMDeviceCollection> outputs;
        UINT count = 0;
        if (FAILED(devices->EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE, &outputs)) || FAILED(outputs->GetCount(&count))) count = 0;
        bool active = false;
        for (UINT i = 0; i < count; ++i) {
            ComPtr<IMMDevice> output;
            ComPtr<IAudioSessionManager2> manager;
            ComPtr<IAudioSessionEnumerator> list;
            int length = 0;
            if (FAILED(outputs->Item(i, &output)) ||
                FAILED(output->Activate(__uuidof(IAudioSessionManager2), CLSCTX_ALL, nullptr, reinterpret_cast<void **>(manager.GetAddressOf()))) ||
                FAILED(manager->GetSessionEnumerator(&list)) || FAILED(list->GetCount(&length))) continue;
            for (int j = 0; j < length; ++j) {
                ComPtr<IAudioSessionControl> control;
                ComPtr<IAudioSessionControl2> owner;
                Session session;
                DWORD id = 0;
                if (FAILED(list->GetSession(j, &control)) || FAILED(control.As(&owner)) || FAILED(owner->GetProcessId(&id)) ||
                    std::find(ours.begin(), ours.end(), id) == ours.end() || FAILED(control.As(&session.volume))) continue;
                LPWSTR id_text = nullptr;
                if (SUCCEEDED(owner->GetSessionInstanceIdentifier(&id_text)) && id_text) {
                    session.id = id_text;
                    CoTaskMemFree(id_text);
                }
                session.before = read(session.volume.Get());
                if (session.before.empty()) continue;
                if (low(session.before)) {
                    // Held by us, or left over from a run that was killed.
                    std::fill(session.before.begin(), session.before.end(), 1.f);
                    for (const auto &one : known) if (one.id == session.id) session.before = one.before;
                }
                AudioSessionState state = AudioSessionStateInactive;
                control->GetState(&state);
                if (sessions.empty() || (state == AudioSessionStateActive && !active)) device = name(output.Get());
                active |= state == AudioSessionStateActive;
                sessions.push_back(std::move(session));
            }
        }
        const bool found = !sessions.empty();
        // One whose output is gone still gets its level back in the end.
        for (auto &one : known)
            if (std::none_of(sessions.begin(), sessions.end(), [&](const Session &now) { return now.id == one.id; }))
                sessions.push_back(std::move(one));
        return found;
    }
    bool hold() {
        bool all = !sessions.empty();
        for (auto &session : sessions) {
            const std::vector<float> levels(session.before.size(), HELD);
            all &= SUCCEEDED(session.volume->SetAllVolumes(static_cast<UINT32>(levels.size()), levels.data(), nullptr));
        }
        return all;
    }
    bool held() const {
        return !sessions.empty() && std::all_of(sessions.begin(), sessions.end(), [](const Session &session) { return low(read(session.volume.Get())); });
    }
    // Puts back only what is still held: a level someone set since then stays.
    void release() {
        for (auto &session : sessions)
            if (low(read(session.volume.Get())))
                session.volume->SetAllVolumes(static_cast<UINT32>(session.before.size()), session.before.data(), nullptr);
        sessions.clear();
    }
    std::wstring fallback() const {
        ComPtr<IMMDevice> output;
        return SUCCEEDED(devices->GetDefaultAudioEndpoint(eRender, eConsole, &output)) ? name(output.Get()) : std::wstring{};
    }
};

// Our own output, a little behind the source so a busy computer does not
// make it stutter.
struct Speaker {
    static constexpr UINT32 LEAD = RATE / 20;
    ComPtr<IAudioClient> client;
    ComPtr<IAudioRenderClient> buffer;
    std::wstring device;
    UINT32 room = 0;
    bool running = false, fading = false, skipping = false;
    double fill = LEAD;
    std::vector<float> last, mixed;
    ~Speaker() { stop(); }

    void open(IMMDeviceEnumerator *devices, const std::wstring &id) {
        stop();
        client.Reset();
        buffer.Reset();
        ComPtr<IMMDevice> output;
        check(devices->GetDevice(id.c_str(), &output));
        check(output->Activate(__uuidof(IAudioClient), CLSCTX_ALL, nullptr, reinterpret_cast<void **>(client.GetAddressOf())));
        const WAVEFORMATEX format = wave();
        check(client->Initialize(AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY,
            2000000, 0, &format, nullptr));
        check(client->GetBufferSize(&room));
        check(client->GetService(IID_PPV_ARGS(&buffer)));
        device = id;
    }
    void stop() {
        if (client && running) {
            client->Stop();
            client->Reset();
        }
        running = skipping = false;
        last.clear();
    }
    void put(const float *samples, UINT32 frames) {
        BYTE *data = nullptr;
        check(buffer->GetBuffer(frames, &data));
        if (samples) std::copy_n(samples, frames * CHANNELS, reinterpret_cast<float *>(data));
        check(buffer->ReleaseBuffer(frames, samples ? 0 : AUDCLNT_BUFFERFLAGS_SILENT));
    }
    // From `from` at its start to `to` at its end.
    const float *blend(const std::vector<float> &from, const std::vector<float> &to) {
        const size_t frames = to.size() / CHANNELS;
        mixed.resize(to.size());
        for (size_t i = 0; i < to.size(); ++i) {
            const float share = static_cast<float>(i / CHANNELS) / static_cast<float>(frames);
            mixed[i] = from[i] * (1 - share) + to[i] * share;
        }
        return mixed.data();
    }
    void play(std::vector<float> &samples) {
        const UINT32 frames = static_cast<UINT32>(samples.size() / CHANNELS);
        UINT32 waiting = 0;
        if (running) check(client->GetCurrentPadding(&waiting));
        if (!waiting) {
            // The beginning, or it ran dry: get ahead once more.
            if (!running) check(client->Reset());
            fading = true;
            fill = LEAD;
            last.clear();
            skipping = false;
            put(nullptr, LEAD);
            waiting = LEAD;
        }
        if (fading) {
            for (size_t i = 0; i < samples.size(); ++i) samples[i] *= static_cast<float>(i / CHANNELS) / static_cast<float>(frames);
            fading = false;
        }
        // The two clocks drift apart by a few frames a minute. Once that adds
        // up, one packet is left out or repeated, blended into its neighbour.
        fill += (waiting - fill) * 0.002;
        if (waiting + frames * 2 > room) return;
        if (skipping) {
            skipping = false;
            put(last.size() == samples.size() ? blend(last, samples) : samples.data(), frames);
        } else if (fill > LEAD * 1.6 && last.size() == samples.size()) {
            skipping = true;
            fill -= frames;
        } else {
            if (fill < LEAD * 0.4 && last.size() == samples.size()) {
                put(blend(samples, last), frames);
                fill += frames;
            }
            put(samples.data(), frames);
        }
        last = samples;
        if (!running) {
            check(client->Start());
            running = true;
        }
    }
};

// Windows runs a thread that plays music ahead of ordinary work.
struct Priority {
    HMODULE library = LoadLibraryW(L"avrt.dll");
    HANDLE task = nullptr;
    Priority() {
        using Set = HANDLE(WINAPI *)(LPCWSTR, LPDWORD);
        DWORD index = 0;
        if (library)
            if (const auto set = reinterpret_cast<Set>(reinterpret_cast<void *>(GetProcAddress(library, "AvSetMmThreadCharacteristicsW"))))
                task = set(L"Audio", &index);
    }
    ~Priority() {
        using Revert = BOOL(WINAPI *)(HANDLE);
        if (library) {
            if (const auto revert = reinterpret_cast<Revert>(reinterpret_cast<void *>(GetProcAddress(library, "AvRevertMmThreadCharacteristics"))))
                if (task) revert(task);
            FreeLibrary(library);
        }
    }
    Priority(const Priority &) = delete;
};

// Plays the source's sound from here while the equalizer has work to do.
struct Shaper {
    Source source;
    Speaker speaker;
    void *context;
    Event event;
    bool shaping = false, resting = false;
    ULONGLONG settled = 0, next = 0, repair = 0, tripped = 0;
    int repairs = 0, trips = 0;
    std::wstring standard;
    Shaper(DWORD pid, void *context, Event event) : source(pid), context(context), event(event) {}
    ~Shaper() { end(); }

    void end() {
        speaker.stop();
        source.release();
        if (shaping) event(context, 5);
        shaping = false;
    }
    void resume() {
        if (!trips || shaping) next = 0;
        repair = 0;
        repairs = 4;
    }
    // While nothing plays the source gets its output back unheard, if the
    // equalizer has no more work.
    void pause(ULONGLONG since) {
        if (GetTickCount64() - since < 150) return;
        speaker.stop();
        if (shaping && resting) end();
    }
    // Once per turn of the loop, while music plays.
    void tend(bool wanted) {
        const ULONGLONG now = GetTickCount64();
        resting = !wanted;
        if (!shaping && !wanted) {
            // What a run that was killed left behind.
            if (!repairs || now < repair) return;
            repair = now + (repairs-- == 2 ? 3000 : 400);
            source.search();
            source.release();
            return;
        }
        if (now < next) return;
        if (shaping) {
            next = now + 1000;
            const std::wstring output = source.fallback();
            const bool moved = output != standard;
            standard = output;
            if (moved || !source.held()) take();
        } else {
            next = now + 40;
            standard = source.fallback();
            if (source.search()) take();
        }
    }
    // Takes over, or lets the source play for itself if that cannot be.
    void take() {
        try {
            source.search();
            if (!source.held()) {
                if (!source.hold()) throw E_FAIL;
                settled = GetTickCount64() + SETTLE_MS;
            }
            if (source.device != speaker.device) speaker.open(source.devices.Get(), source.device);
            if (!shaping) event(context, 4);
            shaping = true;
        } catch (HRESULT) {
            end();
            next = GetTickCount64() + 5000;
        }
    }
    // Back to the level the source plays at. Silence while that is not sure.
    void lift(std::vector<float> &samples) {
        if (!shaping) return;
        float peak = 0;
        for (float sample : samples) peak = std::max(peak, std::fabs(sample));
        if (GetTickCount64() >= settled && (peak > LOUDEST || !source.held())) {
            // Someone else turns it up each time: better plain than silent.
            if (GetTickCount64() - tripped > 10000) trips = 0;
            tripped = GetTickCount64();
            if (++trips > 8) {
                end();
                next = GetTickCount64() + 60000;
                return;
            }
            take();
            settled = GetTickCount64() + SETTLE_MS;
        }
        if (!shaping) return;
        const float gain = GetTickCount64() < settled ? 0.f : 1.f / HELD;
        for (float &sample : samples) sample *= gain;
    }
    void play(std::vector<float> &samples) {
        if (!shaping || samples.empty()) return;
        try {
            speaker.play(samples);
        } catch (HRESULT) {
            // The output is gone, or changed how it plays.
            speaker.device.clear();
            take();
        }
    }
};
}
extern "C" int spotifast_soloist_audio(uint32_t pid, void *context, Control control, Process process, Event event) {
    HRESULT com = CoInitializeEx(nullptr, COINIT_MULTITHREADED);
    if (FAILED(com)) return static_cast<int>(com);
    int result = 0;
    try {
        Capture capture;
        auto activation = Make<Activation>();
        if (!activation || !activation->done.value || !capture.ready.value) throw E_OUTOFMEMORY;
        AUDIOCLIENT_ACTIVATION_PARAMS parameters{};
        parameters.ActivationType = AUDIOCLIENT_ACTIVATION_TYPE_PROCESS_LOOPBACK;
        parameters.ProcessLoopbackParams.TargetProcessId = pid;
        parameters.ProcessLoopbackParams.ProcessLoopbackMode = PROCESS_LOOPBACK_MODE_INCLUDE_TARGET_PROCESS_TREE;
        PROPVARIANT property{};
        property.vt = VT_BLOB;
        property.blob.cbSize = sizeof parameters;
        property.blob.pBlobData = reinterpret_cast<BYTE *>(&parameters);
        ComPtr<IActivateAudioInterfaceAsyncOperation> operation;
        check(ActivateAudioInterfaceAsync(VIRTUAL_AUDIO_DEVICE_PROCESS_LOOPBACK, __uuidof(IAudioClient), &property, activation.Get(), &operation));
        const auto deadline = GetTickCount64() + 10000;
        while (WaitForSingleObject(activation->done.value, 50) != WAIT_OBJECT_0) {
            if ((control(context) & 1) || GetTickCount64() >= deadline) throw HRESULT_FROM_WIN32(ERROR_TIMEOUT);
        }
        check(activation->result);
        capture.client = activation->client;
        const WAVEFORMATEX format = wave();
        check(capture.client->Initialize(AUDCLNT_SHAREMODE_SHARED,
            AUDCLNT_STREAMFLAGS_LOOPBACK | AUDCLNT_STREAMFLAGS_EVENTCALLBACK | AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM,
            0, 0, &format, nullptr));
        check(capture.client->GetService(IID_PPV_ARGS(&capture.packets)));
        check(capture.client->SetEventHandle(capture.ready.value));
        const Priority priority;
        Shaper shaper(pid, context, event);
        bool playing = false, routed = false;
        ULONGLONG stopped = 0;
        std::vector<float> samples;
        samples.reserve(4800);
        while (!(control(context) & 1)) {
            const uint32_t asked = control(context);
            bool wanted = (asked & 2) != 0;
            if (wanted != playing) {
                if (wanted) {
                    shaper.resume();
                    check(capture.client->Start());
                }
                else {
                    check(capture.client->Stop());
                    // Reset can succeed yet leave process loopback silent after
                    // Start on Windows. Drain pending packets without resetting
                    // the WASAPI client; event 2 still clears the Rust DSP/tap.
                    UINT32 pending = 0;
                    check(capture.packets->GetNextPacketSize(&pending));
                    while (pending) {
                        BYTE *data = nullptr;
                        UINT32 frames = 0;
                        DWORD flags = 0;
                        check(capture.packets->GetBuffer(&data, &frames, &flags, nullptr, nullptr));
                        check(capture.packets->ReleaseBuffer(frames));
                        check(capture.packets->GetNextPacketSize(&pending));
                    }
                    event(context, 2);
                    stopped = GetTickCount64();
                }
                playing = wanted;
            }
            if (!playing) {
                shaper.pause(stopped);
                Sleep(25);
                continue;
            }
            shaper.tend((asked & 4) != 0);
            WaitForSingleObject(capture.ready.value, 50);
            UINT32 next = 0;
            check(capture.packets->GetNextPacketSize(&next));
            while (next && !(control(context) & 1)) {
                BYTE *data = nullptr;
                UINT32 frames = 0;
                DWORD flags = 0;
                check(capture.packets->GetBuffer(&data, &frames, &flags, nullptr, nullptr));
                // Bound allocations even if a driver reports an invalid packet.
                if (frames > 24000) { capture.packets->ReleaseBuffer(frames); throw E_UNEXPECTED; }
                samples.resize(static_cast<size_t>(frames) * 2);
                if ((flags & AUDCLNT_BUFFERFLAGS_SILENT) || !data) std::fill(samples.begin(), samples.end(), 0.f);
                else std::copy_n(reinterpret_cast<float *>(data), samples.size(), samples.begin());
                check(capture.packets->ReleaseBuffer(frames));
                if (flags & AUDCLNT_BUFFERFLAGS_DATA_DISCONTINUITY) event(context, 2);
                if (!routed && std::any_of(samples.begin(), samples.end(), [](float x) { return x != 0.f; })) {
                    routed = true; event(context, 1);
                }
                shaper.lift(samples);
                if (control(context) & 2) {
                    process(context, samples.data(), samples.size(), RATE);
                    shaper.play(samples);
                }
                check(capture.packets->GetNextPacketSize(&next));
            }
        }
    } catch (HRESULT error) { result = static_cast<int>(error); }
      catch (...) { result = static_cast<int>(E_FAIL); }
    CoUninitialize();
    return result;
}
