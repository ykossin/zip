#!/bin/bash

# Script to create a private GitHub repository and push the project

set -e

REPO_NAME="zip"
OWNER="ykossin"
GITHUB_TOKEN="${GITHUB_TOKEN:-}"

if [ -z "$GITHUB_TOKEN" ]; then
    echo "Ошибка: Необходим GitHub Personal Access Token"
    echo "Пожалуйста, установите переменную окружения GITHUB_TOKEN"
    echo "Или экспортируйте её: export GITHUB_TOKEN=your_token_here"
    exit 1
fi

echo "Создание приватного репозитория $OWNER/$REPO_NAME..."

# Create private repository via GitHub API
RESPONSE=$(curl -s -w "\n%{http_code}" -X POST \
  -H "Accept: application/vnd.github.v3+json" \
  -H "Authorization: token $GITHUB_TOKEN" \
  https://api.github.com/user/repos \
  -d "{
    \"name\": \"$REPO_NAME\",
    \"private\": true,
    \"description\": \"Library to support the reading and writing of zip files.\"
  }")

HTTP_CODE=$(echo "$RESPONSE" | tail -n1)
BODY=$(echo "$RESPONSE" | sed '$d')

if [ "$HTTP_CODE" -eq 201 ]; then
    echo "✓ Репозиторий успешно создан!"
    echo "$BODY" | grep -o '"clone_url": "[^"]*"' | cut -d'"' -f4
elif [ "$HTTP_CODE" -eq 422 ]; then
    echo "⚠ Репозиторий уже существует, продолжаем..."
else
    echo "✗ Ошибка при создании репозитория (HTTP $HTTP_CODE):"
    echo "$BODY"
    exit 1
fi

echo ""
echo "Обновление git remote..."

# Update remote to point to new repository
git remote set-url origin "https://github.com/$OWNER/$REPO_NAME.git"

echo "✓ Remote обновлен"
echo ""
echo "Добавление всех файлов в git..."

# Add all files
git add .

# Check if there are changes to commit
if git diff --staged --quiet; then
    echo "Нет изменений для коммита"
else
    echo "Создание коммита..."
    git commit -m "Initial commit: zip library project" || echo "Коммит уже существует или нет изменений"
fi

echo ""
echo "Отправка кода в репозиторий..."

# Push to repository
if git push -u origin master 2>&1 | grep -q "fatal"; then
    # If master branch doesn't exist remotely, try main
    git push -u origin master:main || git push -u origin master
else
    echo "✓ Код успешно отправлен!"
fi

echo ""
echo "✓ Готово! Репозиторий доступен по адресу:"
echo "  https://github.com/$OWNER/$REPO_NAME"

