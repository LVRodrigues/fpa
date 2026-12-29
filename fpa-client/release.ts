import { readFileSync, writeFileSync } from 'node:fs';
import moment from 'moment-timezone';

const stamp = moment.tz('America/Sao_Paulo').format();
const files = [
	'src/environments/environment.ts',
	'src/environments/environment.development.ts',
];

const updates = files.map(file => {
	const content = readFileSync(file, 'utf8');
	const release = /release: '[^']*'/;
	if (!release.test(content)) {
		throw new Error(`O arquivo "${file}" deve conter a propriedade "release".`);
	}
	return { file, content: content.replace(release, `release: '${stamp}'`) };
});

for (const { file, content } of updates) {
	writeFileSync(file, content);
}
console.log('Data de distribuição: ' + stamp);
