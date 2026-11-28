// Links every skill in `.agents/skills/` (generic path for any agent) into `.claude/skills/`,
// where Claude Code discovers them. Removes links to skills that no longer exist.
import {
	existsSync,
	lstatSync,
	mkdirSync,
	readdirSync,
	readFileSync,
	readlinkSync,
	rmSync,
	symlinkSync,
} from "node:fs";
import { join, resolve } from "node:path";

const root = resolve(import.meta.dirname, "..");
const source = join(root, ".agents", "skills");
const target = join(root, ".claude", "skills");

const skills = readdirSync(source, { withFileTypes: true })
	.filter(
		(entry) =>
			entry.isDirectory() && existsSync(join(source, entry.name, "SKILL.md")),
	)
	.map((entry) => entry.name);

const linkTo = (name) => `../../.agents/skills/${name}`;
const sameTarget = (a, b) => a.replaceAll("\\", "/").replace(/\/$/, "") === b;

mkdirSync(target, { recursive: true });

for (const name of skills) {
	const path = join(target, name);
	const expected = linkTo(name);
	const stat = lstatSync(path, { throwIfNoEntry: false });

	if (stat?.isSymbolicLink() && sameTarget(readlinkSync(path), expected))
		continue;
	if (stat?.isDirectory()) {
		// A real folder is a Claude-only skill: never overwrite it.
		console.warn(`skipped: .claude/skills/${name} is a folder, not a link`);
		continue;
	}
	// A link pointing elsewhere, or the text file git leaves with `core.symlinks=false`.
	if (stat) rmSync(path);

	try {
		symlinkSync(expected, path, "dir");
		console.log(`linked: .claude/skills/${name} -> ${expected}`);
	} catch (error) {
		if (error.code !== "EPERM") throw error;
		console.error(
			"Windows does not allow creating symbolic links: enable Developer Mode " +
				"(Settings > System > For developers) or run the terminal as administrator.",
		);
		process.exit(1);
	}
}

// Links (or their text placeholders) pointing to skills no longer in `.agents/skills/`.
for (const name of readdirSync(target)) {
	if (skills.includes(name)) continue;
	const path = join(target, name);
	const stat = lstatSync(path);
	const pointsToAgents = stat.isSymbolicLink()
		? readlinkSync(path).replaceAll("\\", "/").includes(".agents/skills/")
		: stat.isFile() &&
			readFileSync(path, "utf8").startsWith("../../.agents/skills/");
	if (!pointsToAgents) continue;
	rmSync(path);
	console.log(`removed: .claude/skills/${name} (skill no longer exists)`);
}
