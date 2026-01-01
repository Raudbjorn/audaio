export type Backend = 'piper' | 'coqui';
export type OutputFormat = 'wav' | 'mp3' | 'ogg';

export interface PiperSettings {
	voice_model: string;
	speaker_id: number;
	length_scale: number;
	noise_scale: number;
	noise_w: number;
	sentence_silence: number;
}

export interface CoquiSettings {
	model: string;
	speaker: string | null;
	language: string | null;
	speed: number;
	split_sentences: boolean;
	speaker_wav: string | null;
	temperature: number;
	top_k: number;
	top_p: number;
	repetition_penalty: number;
	length_penalty: number;
}

export interface AppSettings {
	backend: Backend;
	output_format: OutputFormat;
	auto_play: boolean;
	save_history: boolean;
	models_dir: string | null;
	coqui_server_port: number;
	piper: PiperSettings;
	coqui: CoquiSettings;
}

export interface Voice {
	id: string;
	name: string;
	language: string;
	backend: Backend;
	description: string | null;
	sample_rate: number | null;
	speakers: string[];
}

export interface SynthesisResult {
	audio_data: string;
	format: string;
	sample_rate: number;
	duration_secs: number;
}

export const defaultPiperSettings: PiperSettings = {
	voice_model: '',
	speaker_id: 0,
	length_scale: 1.0,
	noise_scale: 0.667,
	noise_w: 0.8,
	sentence_silence: 0.2
};

export const defaultCoquiSettings: CoquiSettings = {
	model: 'tts_models/en/ljspeech/tacotron2-DDC',
	speaker: null,
	language: null,
	speed: 1.0,
	split_sentences: true,
	speaker_wav: null,
	temperature: 0.65,
	top_k: 50,
	top_p: 0.85,
	repetition_penalty: 2.0,
	length_penalty: 1.0
};
