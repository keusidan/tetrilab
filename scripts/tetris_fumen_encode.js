'use strict';

const fs = require('fs');
const path = require('path');
const tetrisFumen = require(path.resolve(__dirname, '../vendor/tetris-fumen'));

const rows = fs.readFileSync(0, 'utf8')
    .split(/\r?\n/)
    .filter((row) => row.length > 0);
const field = tetrisFumen.Field.create(rows.join(''));

// Search history contains exactly one page: the current fixed field.
process.stdout.write(tetrisFumen.encoder.encode([{ field }]));
