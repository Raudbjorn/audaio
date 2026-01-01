<script lang="ts">
	import { onMount } from 'svelte';
	import {
		synthesize,
		listVoices,
		getSettings,
		saveSettings,
		base64ToAudioUrl,
		downloadAudio,
		checkCoquiAvailable
	} from '$lib/api';
	import type {
		Backend,
		Voice,
		AppSettings,
		SynthesisResult,
		PiperSettings,
		CoquiSettings
	} from '$lib/types';
	import { defaultPiperSettings, defaultCoquiSettings } from '$lib/types';

	let text = $state('Hello! This is a test of the text-to-speech system.');
	let backend: Backend = $state('piper');
	let isLoading = $state(false);
	let error = $state<string | null>(null);
	let audioResult = $state<SynthesisResult | null>(null);
	let audioElement = $state<HTMLAudioElement | null>(null);
	let isPlaying = $state(false);

	let voices = $state<Voice[]>([]);
	let selectedVoice = $state<Voice | null>(null);
	let coquiAvailable = $state(false);

	let piperSettings = $state<PiperSettings>({ ...defaultPiperSettings });
	let coquiSettings = $state<CoquiSettings>({ ...defaultCoquiSettings });
	let autoPlay = $state(true);
	let showAdvanced = $state(false);

	onMount(async () => {
		try {
			const settings = await getSettings();
			backend = settings.backend;
			autoPlay = settings.auto_play;
			piperSettings = { ...defaultPiperSettings, ...settings.piper };
			coquiSettings = { ...defaultCoquiSettings, ...settings.coqui };

			await loadVoices();
			coquiAvailable = await checkCoquiAvailable();
		} catch (e) {
			console.error('Failed to load settings:', e);
		}
	});

	async function loadVoices() {
		try {
			voices = await listVoices(backend);
			if (voices.length > 0 && !selectedVoice) {
				selectedVoice = voices[0];
				if (backend === 'piper') {
					piperSettings.voice_model = selectedVoice.id;
				} else {
					coquiSettings.model = selectedVoice.id;
				}
			}
		} catch (e) {
			console.error('Failed to load voices:', e);
		}
	}

	async function handleBackendChange() {
		selectedVoice = null;
		await loadVoices();
	}

	function handleVoiceSelect(voice: Voice) {
		selectedVoice = voice;
		if (backend === 'piper') {
			piperSettings.voice_model = voice.id;
		} else {
			coquiSettings.model = voice.id;
		}
	}

	async function handleSynthesize() {
		if (!text.trim()) {
			error = 'Please enter some text to synthesize.';
			return;
		}

		isLoading = true;
		error = null;
		audioResult = null;

		try {
			const result = await synthesize(
				text,
				backend,
				backend === 'piper' ? piperSettings : undefined,
				backend === 'coqui' ? coquiSettings : undefined
			);
			audioResult = result;

			if (autoPlay && audioElement) {
				audioElement.src = base64ToAudioUrl(result.audio_data, result.format);
				await audioElement.play();
				isPlaying = true;
			}
		} catch (e) {
			error = e instanceof Error ? e.message : String(e);
		} finally {
			isLoading = false;
		}
	}

	function handleDownload() {
		if (audioResult) {
			const timestamp = new Date().toISOString().replace(/[:.]/g, '-');
			downloadAudio(audioResult.audio_data, audioResult.format, `audaio-${timestamp}`);
		}
	}

	function formatDuration(secs: number): string {
		const mins = Math.floor(secs / 60);
		const remainingSecs = Math.floor(secs % 60);
		return `${mins}:${remainingSecs.toString().padStart(2, '0')}`;
	}
</script>

<main>
	<header>
		<h1>🔊 Audaio</h1>
		<p class="subtitle">Text-to-Speech with Piper & Coqui</p>
	</header>

	<section class="backend-toggle">
		<button
			class:active={backend === 'piper'}
			onclick={() => {
				backend = 'piper';
				handleBackendChange();
			}}
		>
			⚡ Piper
			<span class="badge">Fast</span>
		</button>
		<button
			class:active={backend === 'coqui'}
			onclick={() => {
				backend = 'coqui';
				handleBackendChange();
			}}
		>
			🎭 Coqui
			<span class="badge">Quality</span>
		</button>
	</section>

	<section class="voice-selector">
		<h3>Voice</h3>
		{#if voices.length === 0}
			<p class="no-voices">
				No voices found.
				{#if backend === 'piper'}
					Download Piper models to ~/.local/share/audaio/models/
				{:else}
					Install Coqui TTS: pip install coqui-tts
				{/if}
			</p>
		{:else}
			<div class="voice-list">
				{#each voices as voice}
					<button
						class="voice-item"
						class:selected={selectedVoice?.id === voice.id}
						onclick={() => handleVoiceSelect(voice)}
					>
						<span class="voice-name">{voice.name}</span>
						<span class="voice-lang">{voice.language}</span>
						{#if voice.speakers.length > 0}
							<span class="voice-speakers">{voice.speakers.length} speakers</span>
						{/if}
					</button>
				{/each}
			</div>
		{/if}
	</section>

	<section class="text-input">
		<h3>Text</h3>
		<textarea
			bind:value={text}
			placeholder="Enter text to synthesize..."
			rows="5"
			disabled={isLoading}
		></textarea>
		<div class="char-count">{text.length} characters</div>
	</section>

	<section class="controls">
		<button class="synthesize-btn" onclick={handleSynthesize} disabled={isLoading || !text.trim()}>
			{#if isLoading}
				<span class="spinner"></span> Synthesizing...
			{:else}
				🎙️ Synthesize
			{/if}
		</button>

		<label class="auto-play">
			<input type="checkbox" bind:checked={autoPlay} />
			Auto-play
		</label>

		<button class="toggle-advanced" onclick={() => (showAdvanced = !showAdvanced)}>
			{showAdvanced ? '▼' : '▶'} Advanced Settings
		</button>
	</section>

	{#if showAdvanced}
		<section class="advanced-settings">
			{#if backend === 'piper'}
				<h4>Piper Settings</h4>
				<div class="setting">
					<label>
						Speed (Length Scale)
						<span class="value">{piperSettings.length_scale.toFixed(2)}</span>
					</label>
					<input
						type="range"
						min="0.5"
						max="2.0"
						step="0.05"
						bind:value={piperSettings.length_scale}
					/>
					<small>1.0 = normal, higher = slower</small>
				</div>
				<div class="setting">
					<label>
						Noise Scale
						<span class="value">{piperSettings.noise_scale.toFixed(2)}</span>
					</label>
					<input
						type="range"
						min="0"
						max="1"
						step="0.05"
						bind:value={piperSettings.noise_scale}
					/>
					<small>Phoneme variability</small>
				</div>
				<div class="setting">
					<label>
						Noise W
						<span class="value">{piperSettings.noise_w.toFixed(2)}</span>
					</label>
					<input type="range" min="0" max="1" step="0.05" bind:value={piperSettings.noise_w} />
					<small>Phoneme width variability</small>
				</div>
				<div class="setting">
					<label>
						Sentence Silence
						<span class="value">{piperSettings.sentence_silence.toFixed(2)}s</span>
					</label>
					<input
						type="range"
						min="0"
						max="2"
						step="0.1"
						bind:value={piperSettings.sentence_silence}
					/>
					<small>Pause between sentences</small>
				</div>
				{#if selectedVoice && selectedVoice.speakers.length > 0}
					<div class="setting">
						<label>Speaker ID</label>
						<select bind:value={piperSettings.speaker_id}>
							{#each selectedVoice.speakers as speaker, i}
								<option value={i}>{speaker}</option>
							{/each}
						</select>
					</div>
				{/if}
			{:else}
				<h4>Coqui Settings</h4>
				<div class="setting">
					<label>
						Speed
						<span class="value">{coquiSettings.speed.toFixed(2)}</span>
					</label>
					<input type="range" min="0.5" max="2.0" step="0.1" bind:value={coquiSettings.speed} />
				</div>
				<div class="setting">
					<label>
						Temperature
						<span class="value">{coquiSettings.temperature.toFixed(2)}</span>
					</label>
					<input
						type="range"
						min="0"
						max="1"
						step="0.05"
						bind:value={coquiSettings.temperature}
					/>
					<small>Generation randomness (XTTS)</small>
				</div>
				<div class="setting">
					<label>
						Top-K
						<span class="value">{coquiSettings.top_k}</span>
					</label>
					<input type="range" min="1" max="100" step="1" bind:value={coquiSettings.top_k} />
				</div>
				<div class="setting">
					<label>
						Top-P
						<span class="value">{coquiSettings.top_p.toFixed(2)}</span>
					</label>
					<input type="range" min="0" max="1" step="0.05" bind:value={coquiSettings.top_p} />
				</div>
				<div class="setting">
					<label>
						Repetition Penalty
						<span class="value">{coquiSettings.repetition_penalty.toFixed(1)}</span>
					</label>
					<input
						type="range"
						min="1"
						max="3"
						step="0.1"
						bind:value={coquiSettings.repetition_penalty}
					/>
				</div>
				<div class="setting">
					<label>
						<input type="checkbox" bind:checked={coquiSettings.split_sentences} />
						Split Sentences
					</label>
					<small>Process sentences individually</small>
				</div>
			{/if}
		</section>
	{/if}

	{#if error}
		<section class="error">
			<strong>Error:</strong>
			{error}
		</section>
	{/if}

	{#if audioResult}
		<section class="audio-player">
			<h3>Generated Audio</h3>
			<audio
				bind:this={audioElement}
				src={base64ToAudioUrl(audioResult.audio_data, audioResult.format)}
				controls
				onplay={() => (isPlaying = true)}
				onpause={() => (isPlaying = false)}
				onended={() => (isPlaying = false)}
			></audio>
			<div class="audio-info">
				<span>Duration: {formatDuration(audioResult.duration_secs)}</span>
				<span>Sample Rate: {audioResult.sample_rate} Hz</span>
				<span>Format: {audioResult.format.toUpperCase()}</span>
			</div>
			<button class="download-btn" onclick={handleDownload}>⬇️ Download</button>
		</section>
	{/if}

	<footer>
		<p>
			{#if backend === 'piper'}
				Using Piper TTS • {voices.length} voice{voices.length !== 1 ? 's' : ''} available
			{:else}
				Using Coqui TTS •
				{#if coquiAvailable}
					Server running
				{:else}
					Server not running
				{/if}
			{/if}
		</p>
	</footer>
</main>

<style>
	:global(body) {
		margin: 0;
		font-family:
			'Inter',
			-apple-system,
			BlinkMacSystemFont,
			'Segoe UI',
			Roboto,
			sans-serif;
		background: #1a1a2e;
		color: #eee;
	}

	main {
		max-width: 800px;
		margin: 0 auto;
		padding: 2rem;
	}

	header {
		text-align: center;
		margin-bottom: 2rem;
	}

	h1 {
		margin: 0;
		font-size: 2.5rem;
		background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
		-webkit-background-clip: text;
		-webkit-text-fill-color: transparent;
		background-clip: text;
	}

	.subtitle {
		color: #888;
		margin-top: 0.5rem;
	}

	section {
		margin-bottom: 1.5rem;
	}

	h3 {
		margin: 0 0 0.75rem 0;
		font-size: 1rem;
		color: #888;
		text-transform: uppercase;
		letter-spacing: 0.05em;
	}

	.backend-toggle {
		display: flex;
		gap: 1rem;
		justify-content: center;
	}

	.backend-toggle button {
		padding: 1rem 2rem;
		border: 2px solid #333;
		border-radius: 12px;
		background: #252538;
		color: #eee;
		cursor: pointer;
		transition: all 0.2s;
		font-size: 1rem;
		display: flex;
		align-items: center;
		gap: 0.5rem;
	}

	.backend-toggle button:hover {
		border-color: #667eea;
	}

	.backend-toggle button.active {
		border-color: #667eea;
		background: linear-gradient(135deg, #667eea20 0%, #764ba220 100%);
	}

	.badge {
		font-size: 0.7rem;
		padding: 0.2rem 0.5rem;
		background: #333;
		border-radius: 4px;
		color: #aaa;
	}

	.voice-selector {
		background: #252538;
		border-radius: 12px;
		padding: 1rem;
	}

	.no-voices {
		color: #888;
		font-style: italic;
	}

	.voice-list {
		display: grid;
		gap: 0.5rem;
		max-height: 200px;
		overflow-y: auto;
	}

	.voice-item {
		display: flex;
		align-items: center;
		gap: 1rem;
		padding: 0.75rem 1rem;
		border: 1px solid #333;
		border-radius: 8px;
		background: transparent;
		color: #eee;
		cursor: pointer;
		text-align: left;
		transition: all 0.15s;
	}

	.voice-item:hover {
		border-color: #667eea;
		background: #667eea10;
	}

	.voice-item.selected {
		border-color: #667eea;
		background: #667eea20;
	}

	.voice-name {
		font-weight: 500;
	}

	.voice-lang {
		color: #888;
		font-size: 0.9rem;
	}

	.voice-speakers {
		margin-left: auto;
		font-size: 0.8rem;
		color: #667eea;
	}

	.text-input textarea {
		width: 100%;
		padding: 1rem;
		border: 2px solid #333;
		border-radius: 12px;
		background: #252538;
		color: #eee;
		font-size: 1rem;
		resize: vertical;
		font-family: inherit;
		box-sizing: border-box;
	}

	.text-input textarea:focus {
		outline: none;
		border-color: #667eea;
	}

	.char-count {
		text-align: right;
		color: #666;
		font-size: 0.85rem;
		margin-top: 0.25rem;
	}

	.controls {
		display: flex;
		align-items: center;
		gap: 1rem;
		flex-wrap: wrap;
	}

	.synthesize-btn {
		padding: 1rem 2rem;
		border: none;
		border-radius: 12px;
		background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
		color: white;
		font-size: 1.1rem;
		font-weight: 600;
		cursor: pointer;
		transition: transform 0.15s, box-shadow 0.15s;
		display: flex;
		align-items: center;
		gap: 0.5rem;
	}

	.synthesize-btn:hover:not(:disabled) {
		transform: translateY(-2px);
		box-shadow: 0 4px 20px rgba(102, 126, 234, 0.4);
	}

	.synthesize-btn:disabled {
		opacity: 0.6;
		cursor: not-allowed;
	}

	.spinner {
		display: inline-block;
		width: 1rem;
		height: 1rem;
		border: 2px solid rgba(255, 255, 255, 0.3);
		border-top-color: white;
		border-radius: 50%;
		animation: spin 0.8s linear infinite;
	}

	@keyframes spin {
		to {
			transform: rotate(360deg);
		}
	}

	.auto-play {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		color: #888;
		cursor: pointer;
	}

	.toggle-advanced {
		margin-left: auto;
		padding: 0.5rem 1rem;
		border: 1px solid #333;
		border-radius: 8px;
		background: transparent;
		color: #888;
		cursor: pointer;
		font-size: 0.9rem;
	}

	.toggle-advanced:hover {
		border-color: #667eea;
		color: #eee;
	}

	.advanced-settings {
		background: #252538;
		border-radius: 12px;
		padding: 1.5rem;
	}

	.advanced-settings h4 {
		margin: 0 0 1rem 0;
		color: #667eea;
	}

	.setting {
		margin-bottom: 1rem;
	}

	.setting label {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		margin-bottom: 0.25rem;
		color: #ccc;
	}

	.setting .value {
		margin-left: auto;
		color: #667eea;
		font-family: monospace;
	}

	.setting input[type='range'] {
		width: 100%;
		accent-color: #667eea;
	}

	.setting select {
		width: 100%;
		padding: 0.5rem;
		border: 1px solid #333;
		border-radius: 8px;
		background: #1a1a2e;
		color: #eee;
	}

	.setting small {
		color: #666;
		font-size: 0.8rem;
	}

	.error {
		background: #ff4d4d20;
		border: 1px solid #ff4d4d;
		border-radius: 12px;
		padding: 1rem;
		color: #ff6b6b;
	}

	.audio-player {
		background: #252538;
		border-radius: 12px;
		padding: 1.5rem;
	}

	.audio-player audio {
		width: 100%;
		margin-bottom: 1rem;
	}

	.audio-info {
		display: flex;
		gap: 1.5rem;
		color: #888;
		font-size: 0.9rem;
		margin-bottom: 1rem;
	}

	.download-btn {
		padding: 0.75rem 1.5rem;
		border: 1px solid #667eea;
		border-radius: 8px;
		background: transparent;
		color: #667eea;
		cursor: pointer;
		font-size: 0.95rem;
		transition: all 0.15s;
	}

	.download-btn:hover {
		background: #667eea20;
	}

	footer {
		text-align: center;
		color: #666;
		font-size: 0.9rem;
		margin-top: 2rem;
		padding-top: 1rem;
		border-top: 1px solid #333;
	}
</style>
