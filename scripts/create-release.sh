#!/bin/bash

# Script to create a GitHub release and update Homebrew formula
# Usage: ./scripts/create-release.sh <version>

set -e

VERSION=$1
if [ -z "$VERSION" ]; then
    echo "Usage: $0 <version>"
    echo "Example: $0 0.1.0"
    exit 1
fi

echo "Creating release v$VERSION..."

# Update version in Cargo.toml
sed -i.bak "s/version = \"[^\"]*\"/version = \"$VERSION\"/" Cargo.toml
rm Cargo.toml.bak

# Commit version bump
git add Cargo.toml
git commit -m "Bump version to $VERSION"

# Create and push tag
git tag "v$VERSION"
git push origin "v$VERSION"

echo "Release v$VERSION created!"
echo ""
echo "Next steps:"
echo "1. Wait for GitHub Actions to build and upload the release artifacts"
echo "2. Download the macOS binaries from the release page"
echo "3. Calculate SHA256 hashes:"
echo "   shasum -a 256 deep-repo-x86_64-apple-darwin.tar.gz"
echo "   shasum -a 256 deep-repo-aarch64-apple-darwin.tar.gz"
echo "4. Update the deep-repo.rb formula with the correct SHA256 hashes"
echo "5. Test the formula locally:"
echo "   brew install --build-from-source ./deep-repo.rb"
echo "6. Submit to Homebrew core tap"
