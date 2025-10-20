import React from 'react';

// --- Reusable Animated Card Component ---
export const Card: React.FC<{ children: React.ReactNode; className?: string }> = ({ children, className = '' }) => {
  const [visible, setVisible] = React.useState(false);

  React.useEffect(() => {
    const timer = setTimeout(() => setVisible(true), 50);
    return () => clearTimeout(timer);
  }, []);

  return (
    <div
      className={`w-full transition-all duration-500 ease-in-out ${visible ? 'opacity-100 translate-y-0' : 'opacity-0 translate-y-5'}`}
    >
      <div className={`bg-white/90 backdrop-blur-xl rounded-2xl shadow-2xl p-6 sm:p-8 text-center ${className}`}>
        {children}
      </div>
    </div>
  );
};

// --- Message Box Component ---
interface MessageBoxProps {
  message: string;
  type: 'error' | 'success' | 'info';
}

export const MessageBox: React.FC<MessageBoxProps> = ({ message, type }) => {
  const baseClasses = 'p-4 rounded-lg my-4 text-left border-l-4 text-sm';
  const typeClasses = {
    error: 'bg-red-50 border-red-500 text-red-800',
    success: 'bg-green-50 border-green-500 text-green-800',
    info: 'bg-blue-50 border-blue-500 text-blue-800',
  };

  return <div className={`${baseClasses} ${typeClasses[type]}`}>{message}</div>;
};


// --- Form Input Component ---
interface InputProps extends React.InputHTMLAttributes<HTMLInputElement> {
  label: string;
}

export const Input: React.FC<InputProps> = ({ label, id, ...props }) => (
  <div className="text-left">
    <label htmlFor={id} className="block mb-2 text-sm font-medium text-gray-700">{label}</label>
    <input
      id={id}
      {...props}
      className="w-full px-4 py-3 bg-white border-2 border-gray-300 rounded-lg focus:outline-none focus:border-indigo-500 transition-colors text-gray-900"
    />
  </div>
);


// --- Spinner Component ---
export const Spinner: React.FC = () => (
    <svg className="animate-spin h-5 w-5 text-white" xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24">
      <circle className="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" strokeWidth="4"></circle>
      <path className="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z"></path>
    </svg>
);


// --- Button Component ---
interface ButtonProps extends React.ButtonHTMLAttributes<HTMLButtonElement> {
    isLoading?: boolean;
    variant?: 'primary' | 'secondary';
}

export const Button: React.FC<ButtonProps> = ({ children, isLoading = false, variant = 'primary', className, ...props }) => {
    const baseClasses = "w-full py-3 px-4 font-bold rounded-lg uppercase tracking-wider hover:shadow-lg hover:-translate-y-0.5 transition-all transform focus:outline-none focus:ring-2 focus:ring-offset-2 disabled:shadow-none disabled:transform-none disabled:cursor-not-allowed";
    const variantClasses = {
        primary: "bg-gradient-to-r from-indigo-500 to-purple-600 text-white focus:ring-indigo-500 disabled:bg-gray-400 disabled:from-gray-400",
        secondary: "bg-gray-600 text-white hover:bg-gray-700 focus:ring-gray-500"
    }

    return (
        <button
            disabled={isLoading}
            className={`${baseClasses} ${variantClasses[variant]} ${className}`}
            {...props}
        >
            {isLoading ? (
                <div className="flex items-center justify-center">
                    <Spinner />
                    <span className="ml-3">Đang xử lý...</span>
                </div>
            ) : (
                children
            )}
        </button>
    );
};