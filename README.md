# Description

Ce projet est un filtre des messages spam. Le dataset utilisé est [_SMS Spam Collection Dataset_](https://www.kaggle.com/datasets/uciml/sms-spam-collection-dataset). Pour adapter le dataset au filtre et avoir de meilleurs résultats, des modifications ont été réalisées. Celui utilisé dans le filtre est le fichier _spam_ascii_min.csv_. 

Le filtre est fait en utilisant les mots-clés suivants:
- free
- win
- urgent
- award
- congrat
- claim
- cash

# Usage

Pour lancer ce projet, il suffit de se positionner à la racine et lancer la commande `cargo run --release`.