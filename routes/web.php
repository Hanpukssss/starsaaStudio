<?php

use Illuminate\Support\Facades\Route;

Route::redirect('/', '/login');
Route::view('/dashboard', 'dashboard');
Route::view('/user-dashboard', 'home');
Route::view('/login', 'auth.login');
Route::view('/register', 'auth.register');
