-- Client de passage : vente liée à une fiche créée/retrouvée par téléphone, sans effet sur le grand livre.
ALTER TABLE sales ADD COLUMN walk_in BOOLEAN NOT NULL DEFAULT false;
