'use strict';

const fs = require('fs');
const path = require('path');
const tetrisFumen = require(path.resolve(__dirname, '../vendor/tetris-fumen'));

const source = fs.readFileSync(0, 'utf8').trim();
if (source.length === 0) {
    throw new Error('Fumen input is empty');
}

const pages = tetrisFumen.decoder.decode(source);
if (pages.length === 0) {
    throw new Error('Fumen contains no pages');
}

const page = pages[0];
const field = page.field;
if (page.operation !== undefined) {
    field.fill(page.operation, true);
}

const rows = [];
for (let y = 22; y >= 0; y -= 1) {
    let row = '';
    for (let x = 0; x < 10; x += 1) {
        row += field.at(x, y);
    }
    rows.push(row);
}
while (rows.length > 20 && rows[0] === '__________') {
    rows.shift();
}

process.stdout.write(JSON.stringify(rows));
