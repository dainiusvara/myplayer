import sherpa_onnx,soundfile as sf,sys,glob
d='sherpa-onnx-whisper-base.en/base.en-'
r=sherpa_onnx.OfflineRecognizer.from_whisper(encoder=d+'encoder.int8.onnx',decoder=d+'decoder.int8.onnx',tokens=d+'tokens.txt')
a,sr=sf.read(sys.argv[1],dtype='float32')
import librosa
if a.ndim>1:a=a.mean(1)
if sr!=16000:a=librosa.resample(a,orig_sr=sr,target_sr=16000)
W=int(float(sys.argv[2]))if len(sys.argv)>2 else 14
for i in range(0,len(a),W*16000):
    s=r.create_stream();s.accept_waveform(16000,a[i:i+W*16000]);r.decode_stream(s);print(i//16000,s.result.text)
