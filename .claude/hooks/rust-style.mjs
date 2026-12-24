// Puts the google-rust-style skill in context the first time a session touches Rust...
import { existsSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';

const input = JSON.parse(readFileSync(0, 'utf8'));
const marker = join(tmpdir(), `rust-style-${input.session_id}-${input.agent_id ?? 'main'}`);

if (input.hook_event_name === 'SessionStart') {
    rmSync(marker, { force: true });
    process.exit(0);
}

const { file_path: file = '', command = '', skill = '' } = input.tool_input;
const isLoadingSkill = skill === 'google-rust-style';
const touchesRust = file.endsWith('.rs') || /\.rs\b|openspec instructions (design|apply)/.test(command);

if (existsSync(marker) || !(isLoadingSkill || touchesRust)) process.exit(0);

writeFileSync(marker, '');

if (isLoadingSkill) process.exit(0);

const rules = readFileSync(new URL('../../.agents/skills/google-rust-style/SKILL.md', import.meta.url), 'utf8');
const isWriting = ['Edit', 'Write'].includes(input.tool_name);

console.log(
    JSON.stringify({
        hookSpecificOutput: {
            hookEventName: 'PreToolUse',
            ...(isWriting
                ? {
                      permissionDecision: 'deny',
                      permissionDecisionReason: `Project Rust rules, shown once. Apply them, then retry this edit.\n\n${rules}`,
                  }
                : { additionalContext: `Project Rust rules (google-rust-style skill, already loaded):\n\n${rules}` }),
        },
    }),
);
