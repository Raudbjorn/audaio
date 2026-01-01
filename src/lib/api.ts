import { invoke } from '@tauri-apps/api/core';
import type {
	Backend,
	Voice,
	SynthesisResult,
	AppSettings,
	PiperSettings,
	CoquiSettings
} from './types';

export async function synthesize(
	text: string,
	backend: Backend,
	piperSettings?: PiperSettings,
	coquiSettings?: CoquiSettings
): Promise<SynthesisResult> {
	return invoke('synthesize', {
		text,
		backend,
		piperSettings,
		coquiSettings
	});
}

export async function synthesizePreview(voiceId: string, backend: Backend): Promise<SynthesisResult> {
	return invoke('synthesize_preview', { voiceId, backend });
}

export async function listVoices(backend?: Backend): Promise<Voice[]> {
	return invoke('list_voices', { backend: backend ?? null });
}

export async function getVoice(voiceId: string): Promise<Voice | null> {
	return invoke('get_voice', { voiceId });
}

export async function checkCoquiAvailable(): Promise<boolean> {
	return invoke('check_coqui_available');
}

export async function startCoquiServer(model?: string): Promise<void> {
	return invoke('start_coqui_server', { model: model ?? null });
}

export async function stopCoquiServer(): Promise<void> {
	return invoke('stop_coqui_server');
}

export async function getSettings(): Promise<AppSettings> {
	return invoke('get_settings');
}

export async function saveSettings(settings: AppSettings): Promise<void> {
	return invoke('save_settings', { settings });
}

export async function resetSettings(): Promise<AppSettings> {
	return invoke('reset_settings');
}

export async function getModelsDir(): Promise<string> {
	return invoke('get_models_dir');
}

export async function getAppDataDir(): Promise<string> {
	return invoke('get_app_data_dir');
}

export function base64ToAudioUrl(base64: string, format: string): string {
	const mimeType = format === 'mp3' ? 'audio/mpeg' : `audio/${format}`;
	return `data:${mimeType};base64,${base64}`;
}

export function downloadAudio(base64: string, format: string, filename: string) {
	const url = base64ToAudioUrl(base64, format);
	const a = document.createElement('a');
	a.href = url;
	a.download = `${filename}.${format}`;
	document.body.appendChild(a);
	a.click();
	document.body.removeChild(a);
}
