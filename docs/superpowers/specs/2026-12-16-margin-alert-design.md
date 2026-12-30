# Alerte de marge minimale — conception

## Intention
Signaler, sans bloquer les flux de marchandises, quand un produit se vend ou se valorise
sous son seuil de marge, et empêcher seulement la **vente à perte**. Les prix restent
uniquement définis dans le catalogue ; le stock et la comptabilité restent au **coût réel**
saisi à l'achat.

## Objectifs
- Seuil de marge minimale par produit, avec un défaut global.
- Avertissement à la modification du prix catalogue sous le seuil (Admin, motif, audité).
- Avertissement à l'achat ou à la réception qui fait passer le CUMP sous le seuil, et
  indicateur sur le tableau de bord.
- Avertissement visible à la caisse quand le prix catalogue est sous le seuil.
- Blocage de la vente dont le prix est inférieur au CUMP (vente à perte), levable par un
  Admin avec motif, audité.

## Non-objectifs (v1)
Blocage d'un achat ou d'une réception ; alerte par e-mail ou notification push ; prix
d'achat de référence au catalogue (sujet séparé) ; seuil par conditionnement (seuil par
produit seulement) ; modification automatique de prix.

## Anti-objectifs
- Modifier la valorisation du stock (CUMP) ou le calcul de `sale_service::create`, sauf le
  contrôle ajouté.
- Permettre un prix saisi librement à la caisse.
- Bloquer un flux de marchandise déjà entrée ou sortie.

## Règles
- **Marge** = (prix catalogue − CUMP courant) / prix catalogue, calculée à la lecture,
  en `NUMERIC` ; aucun arrondi intermédiaire, aucun `float`.
- **Seuil** : taux `NUMERIC` entre 0 et 100 %, stocké par produit. Si vide, le seuil global
  s'applique. Le seuil global est saisi par un Admin.
- **Vente à perte** : refus si prix catalogue < CUMP. Exception : Admin avec motif, trace
  dans le journal (`sale.loss_override`).
- **Avertissement** : le serveur renvoie l'alerte dans la réponse (sans bloquer) ; l'interface
  l'affiche.
- Seul un Admin modifie le seuil (audité `product.margin_threshold`).

## Décision de méthode de coût
- Le coût de revient reste le **CUMP** (coût moyen pondéré) : la marge se calcule au CUMP
  courant, comme dans tout le projet (`0003_stock.sql`).
- Le FIFO par lots (proposé en comparaison) est **écarté** pour cette étape : il toucherait
  ventes, annulations, retours, transferts, inventaires, valeur comptable, commissions et
  ventes hors ligne. Il ne peut pas se traiter ici et demanderait une spécification séparée,
  validée par le comptable.
- Pas de prix d'achat stocké sur le conditionnement : le coût réel est saisi à chaque achat.
- Une vue « coût par achat » (lecture seule) reste possible plus tard, sans changer la méthode.

## Approches
- **A (retenue)** : colonne de seuil sur le produit, contrôle côté serveur dans la
  transaction de vente, avertissements renvoyés dans les réponses existantes. Pas de nouvelle
  table.
- B : table de règles par dépôt — plus lourd, non nécessaire en v1 car les prix et le
  stock sont déjà par dépôt sur le produit.

## Tests
- Marge calculée exacte (fractions décimales) et seuil global appliqué si vide.
- Vente à perte refusée ; même vente acceptée avec exception Admin et audit.
- Vente Staff à perte refusée sans exception.
- Avertissement présent sans blocage quand la marge est entre CUMP et seuil.
- Achat qui fait baisser la marge sous le seuil : achat enregistré, avertissement renvoyé.

## Questions ouvertes
- Aucune question ouverte pour la v1 : la vente à perte est bloquée avec exception Admin, et le seuil est par produit avec défaut global.
