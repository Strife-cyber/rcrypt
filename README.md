# 🔐 RCrypt - Protection de fichiers

Une application moderne et performante pour chiffrer et déchiffrer vos fichiers et dossiers en toute sécurité, avec une interface graphique intuitive.

## ✨ Fonctionnalités

- 🔒 **Chiffrement sécurisé** : Utilise AES-256-GCM pour un chiffrement robuste
- 📁 **Support fichiers et dossiers** : Chiffrez des fichiers individuels ou des dossiers entiers
- 🗜️ **Compression ZIP optionnelle** : Réduisez la taille des fichiers avant le chiffrement
- 📊 **Barres de progression en temps réel** : Suivez l'avancement des opérations avec des barres de progression précises
- ⚡ **Performance optimisée** : Utilise jusqu'à 80% du CPU avec parallélisation et buffers optimisés
- 🔑 **Gestion des mots de passe** : Toggle de visibilité pour les mots de passe
- 🎨 **Interface moderne** : UI intuitive avec onglets et design épuré
- 🚀 **Opérations asynchrones** : L'interface reste responsive même pendant les opérations longues

## 🛠️ Installation

### Prérequis

- Rust (version 1.70 ou supérieure)
- Cargo (généralement inclus avec Rust)

### Compilation

```bash
# Cloner le dépôt (si applicable)
git clone <url-du-repo>
cd rcrypt

# Compiler en mode release (recommandé pour les performances)
cargo build --release

# L'exécutable sera dans target/release/rcrypt.exe (Windows)
# ou target/release/rcrypt (Linux/Mac)
```

### Dépendances

Le projet utilise les dépendances suivantes :
- `eframe` / `egui` : Interface graphique
- `zip` : Compression et décompression
- `aes-gcm` : Chiffrement AES-256-GCM
- `tokio` : Opérations asynchrones
- `rayon` : Parallélisation
- `rfd` : Dialogs de fichiers
- `anyhow` : Gestion d'erreurs

## 📖 Utilisation

### Lancement

```bash
# Mode debug (développement)
cargo run

# Mode release (production)
cargo run --release
```

### Interface utilisateur

1. **Onglet "Chiffrer"** :
   - Sélectionnez le type (Fichier ou Dossier)
   - Choisissez le fichier/dossier à chiffrer
   - Activez/désactivez la compression ZIP (optionnel)
   - Entrez votre mot de passe
   - Cliquez sur "Chiffrer"

2. **Onglet "Déchiffrer"** :
   - Sélectionnez le fichier `.enc` à déchiffrer
   - Entrez votre mot de passe
   - Choisissez le dossier de destination (optionnel)
   - Cliquez sur "Déchiffrer"

### Format des fichiers

- Les fichiers chiffrés ont l'extension `.enc`
- Les fichiers originaux sont supprimés après le chiffrement (sécurité)
- Les fichiers déchiffrés sont extraits dans le dossier spécifié

## 🔒 Sécurité

- **Algorithme** : AES-256-GCM (Advanced Encryption Standard avec Galois/Counter Mode)
- **Dérivation de clé** : PBKDF2 avec SHA-256
- **Nonce aléatoire** : Généré pour chaque fichier chiffré
- **Suppression sécurisée** : Les fichiers originaux sont supprimés après chiffrement

⚠️ **Important** : Perdre votre mot de passe signifie perdre l'accès à vos fichiers. Assurez-vous de le conserver en sécurité.

## ⚡ Performances

### Optimisations implémentées

- **Buffers de 2 MB** : Réduit les appels système et améliore le débit
- **Parallélisation** : Utilise tous les cœurs CPU disponibles pour les dossiers
- **Opérations asynchrones** : L'interface reste responsive
- **Mise à jour de progression optimisée** : Réduit la surcharge

### Temps estimés (sur un CPU moderne)

- **Fichier de 2 GB** : ~3-6 minutes (selon CPU et compression)
- **Dossier avec 100 fichiers** : ~1-3 minutes (parallélisation active)
- **Utilisation CPU** : 60-80% pendant les opérations

## 🏗️ Architecture

```
src/
├── main.rs              # Point d'entrée
├── secure.rs            # Fonctions de chiffrement/déchiffrement
├── crypt/               # Module de chiffrement
│   └── crypter.rs       # Implémentation AES-GCM
├── zip/                 # Module de compression
│   └── zipping.rs       # Compression/décompression ZIP
├── keys/                # Gestion des clés
│   └── encryption_key.rs # Dérivation de clés
├── helpers.rs           # Fonctions utilitaires
└── ui/                  # Interface utilisateur
    ├── app.rs           # État de l'application
    ├── components.rs    # Composants UI
    ├── layout.rs        # Organisation de la mise en page
    └── progress.rs      # Suivi de progression
```

## 🧪 Tests

```bash
# Lancer tous les tests
cargo test

# Lancer les tests avec output
cargo test -- --nocapture
```

## 📝 Notes techniques

- **Streaming** : Les fichiers sont traités par chunks, pas chargés entièrement en mémoire
- **Thread-safe** : Utilise des canaux pour la communication entre threads
- **Gestion d'erreurs** : Utilise `anyhow` pour une gestion d'erreurs robuste
- **Cross-platform** : Fonctionne sur Windows, Linux et macOS

## 🐛 Problèmes connus

- Les très gros fichiers (>10 GB) peuvent prendre beaucoup de temps
- La compression peut être lente sur des fichiers déjà compressés (vidéos, images)

## 📄 Licence

[Spécifiez votre licence ici]

## 🤝 Contribution

Les contributions sont les bienvenues ! N'hésitez pas à ouvrir une issue ou une pull request.

## 👤 Auteur

[Votre nom]

---

**Note** : Ce projet est fourni "tel quel" sans garantie. Utilisez-le à vos propres risques.

