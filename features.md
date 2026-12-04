## Retenu pour la v1

**Accès et permissions**
- Le token est généré par l'engine, qui garde une map Token ↔ Player pour vérifier les connexions.
- Les clients connectés s'affichent en bas à droite, avec la tête de chaque joueur.
- Le lien Client ↔ Player reste à réfléchir (notamment pour l'exécution en jeu).

**Publication et extensions**
- Des avertissements avant `Push` : refs cassées, kinds inconnus, etc.
- Un écran des extensions, avec load/unload depuis le panel.

**Édition**
- Undo/redo : un bouton et Ctrl+Z / Ctrl+Y.
- `UpdateEntry` ne met à jour que les fields (patch par champ).
- Une requête batch atomique, pour les opérations composées comme dupliquer.
- Des erreurs typées, mais sans grosse enum à maintenir.
- Des notes sur les entrées et sur les pages.

**Interface**
- Des dialogs refaits proprement, en remplacement de `window.confirm`.
- Les champs de jeu (items, biomes, etc.) restent des ids texte, comme `minecraft:stone`.

**Cadre du projet**
- v1 en mono serveur.
- Le guide utilisateur est la doc, rien de préinstallé (pas de templates).

## Gardé pour plus tard
- Un système de permissions plus complet.
- Un journal d'audit.
- Des sélecteurs de jeu (items, biomes, sons) à la place des ids texte.

## Écarté
- TLS, vérification d'Origin et CSP.
- Snapshots, rollback, export et import (gérés par l'hébergeur).
- Console live des `Fire`/`Trigger`.
- Copier-coller entre serveurs.

## Pas encore tranché
- Les liens profonds `#page/entry`, à cause du token dans l'URL.
- Le diff dev → live avant push.
- Un auteur sur chaque `Event`.
- Tout ce que tu n'as pas commenté : backlinks, mini-map, recherche dans le contenu, outils pour devs d'extensions, accessibilité, perf, tests, CI.