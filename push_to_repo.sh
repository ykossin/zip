#!/bin/bash
# Скрипт для обновления remote и отправки кода в существующий репозиторий

set -e

REPO_NAME="zip"
OWNER="ykossin"

echo "Обновление git remote на https://github.com/$OWNER/$REPO_NAME.git..."
git remote set-url origin "https://github.com/$OWNER/$REPO_NAME.git"

echo "Добавление всех файлов..."
git add .

# Проверка изменений
if ! git diff --staged --quiet; then
    echo "Создание коммита..."
    git commit -m "Initial commit: zip library project" || echo "Коммит уже существует"
else
    echo "Нет изменений для коммита"
fi

echo "Отправка кода в репозиторий..."
git push -u origin master || git push -u origin master:main

echo "✅ Готово! Репозиторий: https://github.com/$OWNER/$REPO_NAME"

