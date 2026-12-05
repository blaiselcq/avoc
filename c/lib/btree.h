#pragma once

#include <stdint.h>
#include <stdlib.h>
#include <unistd.h>

typedef struct btreenode {
    int64_t data;
    struct btreenode* left;
    struct btreenode* right;
} btreenode;

btreenode* btree_init(int64_t data)
{
    btreenode* node = malloc(sizeof(btreenode));
    node->left = NULL;
    node->right = NULL;
    node->data = data;
    return node;
}

btreenode* btree_insert(int64_t data, btreenode* node)
{
    if (node == NULL) {
        node = btree_init(data);
        return node;
    }

    if (data == node->data)
        return node;

    if (data < node->data) {
        if (node->left == NULL) {
            node->left = btree_init(data);
            return node->left;
        }
        return btree_insert(data, node->left);
    }
    if (node->right == NULL) {
        node->right = btree_init(data);
        return node->right;
    }
    return btree_insert(data, node->right);
}

size_t btree_size(const btreenode* node)
{
    if (node == NULL)
        return 0;

    return btree_size(node->left) + btree_size(node->right) + 1;
}

void btree_clean(btreenode* node)
{
    if (node == NULL)
        return;
    btree_clean(node->left);
    btree_clean(node->right);
    free(node);
}
