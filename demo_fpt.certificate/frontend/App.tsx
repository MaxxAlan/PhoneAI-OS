import React from 'react';
import { AuthProvider, useAuthContext } from './contexts/AuthContext';
import { Auth } from './components/Auth';
import { Dashboard } from './components/Dashboard';

/**
 * This component consumes the AuthContext to decide which view to render.
 * It's kept separate to ensure it can access the context provided by AuthProvider.
 */
const AppContent: React.FC = () => {
  const { user } = useAuthContext();

  return (
    <main className="min-h-screen w-full flex items-center justify-center p-4 bg-gradient-to-br from-indigo-500 via-purple-500 to-pink-500 font-sans">
      {!user ? <Auth /> : <Dashboard />}
    </main>
  );
};

/**
 * The main App component now simply sets up the authentication context
 * for the rest of the application.
 */
const App: React.FC = () => {
  return (
    <AuthProvider>
      <AppContent />
    </AuthProvider>
  );
};

export default App;
