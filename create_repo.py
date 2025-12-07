#!/usr/bin/env python3
"""
Скрипт для создания приватного репозитория на GitHub и публикации проекта
"""

import os
import sys
import subprocess
import json
from urllib.request import Request, urlopen
from urllib.error import HTTPError, URLError

REPO_NAME = "zip"
OWNER = "ykossin"
GITHUB_API_URL = "https://api.github.com"

def get_github_token():
    """Получить GitHub токен из переменной окружения"""
    token = os.environ.get("GITHUB_TOKEN")
    if not token:
        print("❌ Ошибка: Необходим GitHub Personal Access Token")
        print("\nПожалуйста, установите переменную окружения GITHUB_TOKEN:")
        print("  export GITHUB_TOKEN=your_token_here")
        print("\nИли запустите скрипт с токеном:")
        print("  GITHUB_TOKEN=your_token_here python3 create_repo.py")
        print("\nДля создания токена:")
        print("  1. Перейдите на https://github.com/settings/tokens")
        print("  2. Нажмите 'Generate new token (classic)'")
        print("  3. Выберите права: 'repo' (полный доступ к репозиториям)")
        print("  4. Скопируйте токен и используйте его")
        sys.exit(1)
    return token

def create_repository(token):
    """Создать приватный репозиторий через GitHub API"""
    url = f"{GITHUB_API_URL}/user/repos"
    
    data = {
        "name": REPO_NAME,
        "private": True,
        "description": "Library to support the reading and writing of zip files."
    }
    
    headers = {
        "Accept": "application/vnd.github.v3+json",
        "Authorization": f"Bearer {token}",
        "Content-Type": "application/json"
    }
    
    try:
        req = Request(url, data=json.dumps(data).encode(), headers=headers, method="POST")
        with urlopen(req) as response:
            result = json.loads(response.read().decode())
            print(f"✅ Репозиторий успешно создан!")
            print(f"   URL: {result['html_url']}")
            return result['clone_url']
    except HTTPError as e:
        if e.code == 422:
            # Repository already exists
            print("⚠️  Репозиторий уже существует, продолжаем...")
            return f"https://github.com/{OWNER}/{REPO_NAME}.git"
        else:
            error_body = e.read().decode()
            print(f"❌ Ошибка при создании репозитория (HTTP {e.code}):")
            try:
                error_json = json.loads(error_body)
                print(f"   {error_json.get('message', error_body)}")
            except:
                print(f"   {error_body}")
            sys.exit(1)
    except URLError as e:
        print(f"❌ Ошибка сети: {e}")
        sys.exit(1)

def setup_git_remote(clone_url):
    """Настроить git remote"""
    print("\n📝 Обновление git remote...")
    subprocess.run(["git", "remote", "set-url", "origin", clone_url], check=True)
    print("✅ Remote обновлен")

def commit_and_push():
    """Добавить файлы, создать коммит и отправить"""
    print("\n📦 Добавление файлов в git...")
    subprocess.run(["git", "add", "."], check=True)
    
    # Проверить, есть ли изменения для коммита
    result = subprocess.run(["git", "diff", "--staged", "--quiet"], 
                          capture_output=True)
    if result.returncode == 0:
        print("ℹ️  Нет изменений для коммита")
    else:
        print("💾 Создание коммита...")
        try:
            subprocess.run(["git", "commit", "-m", "Initial commit: zip library project"], 
                         check=True, capture_output=True)
            print("✅ Коммит создан")
        except subprocess.CalledProcessError:
            print("ℹ️  Коммит уже существует или нет изменений")
    
    print("\n🚀 Отправка кода в репозиторий...")
    try:
        # Попробовать отправить в master
        subprocess.run(["git", "push", "-u", "origin", "master"], check=True)
        print("✅ Код успешно отправлен!")
    except subprocess.CalledProcessError:
        # Если master не существует, попробовать main
        try:
            subprocess.run(["git", "push", "-u", "origin", "master:main"], check=True)
            print("✅ Код успешно отправлен в ветку main!")
        except subprocess.CalledProcessError:
            print("❌ Ошибка при отправке кода")
            print("Попробуйте выполнить вручную: git push -u origin master")
            sys.exit(1)

def main():
    print("=" * 60)
    print("Создание приватного репозитория на GitHub")
    print("=" * 60)
    print(f"Владелец: {OWNER}")
    print(f"Репозиторий: {REPO_NAME}")
    print(f"Приватный: Да")
    print("=" * 60)
    
    token = get_github_token()
    clone_url = create_repository(token)
    setup_git_remote(clone_url)
    commit_and_push()
    
    print("\n" + "=" * 60)
    print("✅ Готово! Репозиторий доступен по адресу:")
    print(f"   https://github.com/{OWNER}/{REPO_NAME}")
    print("=" * 60)

if __name__ == "__main__":
    main()

